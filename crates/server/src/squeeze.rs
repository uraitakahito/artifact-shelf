//! 縮めの子（`artifact-shelf-server shrink`）がする計算: png・jpg の byte を読み、非可逆の WebP にする。DB は開かない
//! （元の byte は server が stdin に渡し、縮めた byte を stdout で受け取る。[`crate::shrink`]）。
//!
//! - 画素の数が上限を越える物・WebP の辺の上限（16383）を越える物は縮めない（[`Outcome::Skip`] の `large`）。
//!   大きな画像の memory の山を、server と分け合う container の memory（200 MB）に載せないため。
//! - 動く png（APNG）は縮めない（`animated`。WebP にすると初めの 1 枚だけになる）。
//! - JPEG の EXIF の向き（Orientation）は、縮める前に画素に当てる（browser は JPEG の向きを当てて映すが、出す WebP には EXIF を
//!   付けないので、当てないと縦の写真が寝る）。ほかの EXIF（位置など）は落とす。
//! - 色の profile（ICC。Mac の画面の写しの Display P3 など）は、WebP の ICCP の chunk に入れて残す。
//! - 透けが無ければ RGB で、あれば RGBA で縮める（libwebp の簡単な API。質のほかは cwebp の既定と同じ）。
use std::io::{Cursor, Read, Write};
use std::process::ExitCode;

use image::metadata::Orientation;
use image::{DynamicImage, ImageDecoder, ImageReader};

/// 縮めない訳: 画素が多すぎる。
pub const LARGE: &str = "large";
/// 縮めない訳: 動く png。
pub const ANIMATED: &str = "animated";
/// 子が「縮めない」を返す時の終了コード（訳は stderr の 1 行）。
pub const SKIP_EXIT: u8 = 3;
/// WebP の幅と高さの上限。
const WEBP_MAX_SIDE: u32 = 16383;

/// 縮めの結び。
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    /// 縮めた WebP の byte。
    Webp(Vec<u8>),
    /// 縮めない（訳）。
    Skip(&'static str),
}

/// png・jpg の byte を、質 `quality`（0〜100）の WebP にする。画素が `max_pixels` を越えれば縮めない。読めない・縮められない時は訳。
pub fn squeeze(input: &[u8], quality: f32, max_pixels: u64) -> Result<Outcome, String> {
    if is_apng(input) {
        return Ok(Outcome::Skip(ANIMATED));
    }
    let mut decoder = ImageReader::new(Cursor::new(input))
        .with_guessed_format()
        .map_err(|e| format!("read: {e}"))?
        .into_decoder()
        .map_err(|e| format!("decode: {e}"))?;
    let (width, height) = decoder.dimensions();
    if u64::from(width) * u64::from(height) > max_pixels
        || width > WEBP_MAX_SIDE
        || height > WEBP_MAX_SIDE
    {
        return Ok(Outcome::Skip(LARGE));
    }
    // 読めない向き・profile は、無い物として縮める（中身の画素は読めるので）。
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let icc = decoder.icc_profile().ok().flatten();
    let mut image = DynamicImage::from_decoder(decoder).map_err(|e| format!("decode: {e}"))?;
    image.apply_orientation(orientation);
    let (width, height) = (image.width(), image.height());
    let webp = encode(image, quality)?;
    // 画素は RGB にして縮めるので、RGB の profile だけを残す（CMYK・gray の profile を RGB の画素に付けると色がずれる）。
    let webp = match icc.filter(|icc| icc.get(16..20) == Some(b"RGB ".as_slice())) {
        Some(icc) => with_icc(&webp, &icc, width, height)?,
        None => webp,
    };
    Ok(Outcome::Webp(webp))
}

/// 画素を WebP にする。画素の写しは作らない（memory の山を元の画素と libwebp の分にとどめる）: 8 bit の RGB・RGBA は
/// その buffer をそのまま渡し、ほかの形（16 bit・gray など）だけ 1 度変える（元を使い切る `into_*`）。
/// 透けの無い RGBA もそのまま渡す（libwebp は、どの画素も透けていなければ透けの層を付けない）。
fn encode(image: DynamicImage, quality: f32) -> Result<Vec<u8>, String> {
    let (width, height) = (image.width(), image.height());
    let (pixels, channels) = match image {
        DynamicImage::ImageRgb8(buffer) => (buffer.into_raw(), 3),
        DynamicImage::ImageRgba8(buffer) => (buffer.into_raw(), 4),
        other if other.color().has_alpha() => (other.into_rgba8().into_raw(), 4),
        other => (other.into_rgb8().into_raw(), 3),
    };
    let side = |v: u32| i32::try_from(v).map_err(|_| "too large".to_owned());
    let (w, h, stride) = (side(width)?, side(height)?, side(width * channels)?);
    let mut out: *mut u8 = std::ptr::null_mut();
    // SAFETY: pixels は幅 × 高さ × channels の byte を持ち、stride はその 1 行の byte の数。libwebp が out に確保した物は、
    // 長さ len の間だけ読み、写してから WebPFree で返す。
    let len = unsafe {
        if channels == 4 {
            libwebp_sys::WebPEncodeRGBA(pixels.as_ptr(), w, h, stride, quality, &mut out)
        } else {
            libwebp_sys::WebPEncodeRGB(pixels.as_ptr(), w, h, stride, quality, &mut out)
        }
    };
    if len == 0 || out.is_null() {
        return Err("WebP encode failed".to_owned());
    }
    // SAFETY: 上の通り。
    let webp = unsafe {
        let webp = std::slice::from_raw_parts(out, len).to_vec();
        libwebp_sys::WebPFree(out.cast());
        webp
    };
    Ok(webp)
}

/// png の中に、動く png の印（`acTL`。画素の chunk `IDAT` より前に置かれる）があるか。
fn is_apng(bytes: &[u8]) -> bool {
    if !bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        return false;
    }
    let mut at = 8;
    while let Some(head) = bytes.get(at..at + 8) {
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        match &head[4..8] {
            b"acTL" => return true,
            b"IDAT" | b"IEND" => return false,
            _ => at = at.saturating_add(12).saturating_add(len),
        }
    }
    false
}

/// RIFF の chunk を 1 つ足す（中身が奇数の長さなら 0 を 1 つ詰める）。
fn push_chunk(out: &mut Vec<u8>, fourcc: &[u8; 4], data: &[u8]) {
    out.extend_from_slice(fourcc);
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(data);
    if data.len() % 2 == 1 {
        out.push(0);
    }
}

/// VP8X の flags の ICC の bit。
const VP8X_ICC: u8 = 0x20;

/// libwebp の出した WebP に、色の profile（ICCP の chunk）を足す。簡単な形（VP8 の chunk だけ）なら、広げた形の頭（VP8X）を
/// 作って前に置く。広げた形（透けのある物は ALPH があるので VP8X で出る）なら、ICC の bit を立て、VP8X の直後に置く（WebP の
/// 決まり: ICCP は VP8X のすぐ後）。
fn with_icc(webp: &[u8], icc: &[u8], width: u32, height: u32) -> Result<Vec<u8>, String> {
    if webp.len() < 20 || &webp[0..4] != b"RIFF" || &webp[8..12] != b"WEBP" {
        return Err("not a WebP from libwebp".to_owned());
    }
    let chunks = &webp[12..];
    let mut out = Vec::with_capacity(webp.len() + icc.len() + 32);
    out.extend_from_slice(b"RIFF\0\0\0\0WEBP");
    match &chunks[0..4] {
        b"VP8X" if chunks.len() >= 18 => {
            let mut head = chunks[..18].to_vec();
            head[8] |= VP8X_ICC;
            out.extend_from_slice(&head);
            push_chunk(&mut out, b"ICCP", icc);
            out.extend_from_slice(&chunks[18..]);
        }
        b"VP8 " => {
            let mut head = [0u8; 10];
            head[0] = VP8X_ICC;
            head[4..7].copy_from_slice(&(width - 1).to_le_bytes()[..3]);
            head[7..10].copy_from_slice(&(height - 1).to_le_bytes()[..3]);
            push_chunk(&mut out, b"VP8X", &head);
            push_chunk(&mut out, b"ICCP", icc);
            out.extend_from_slice(chunks);
        }
        other => return Err(format!("unexpected WebP chunk {other:?}")),
    }
    let size = u32::try_from(out.len() - 8).map_err(|_| "too large".to_owned())?;
    out[4..8].copy_from_slice(&size.to_le_bytes());
    Ok(out)
}

/// 縮めの子の本体。引数は `--quality <0〜100>` と `--max-pixels <数>`。stdin の byte を縮め、WebP を stdout に書いて 0 で終わる。
/// 縮めない時は訳を stderr に 1 行書いて [`SKIP_EXIT`]、読めない・縮められない時は訳を stderr に書いて 1。
/// 起きたら初めに、memory が尽きた時に kernel が止めるのが自分（子）になるよう、自分の oom_score_adj を 1000 にする
/// （Linux だけ。上げるのは特権が要らない。書けなくても続ける）。
pub fn child_main(args: &[String]) -> ExitCode {
    let _ = std::fs::write("/proc/self/oom_score_adj", "1000");
    let (Some(quality), Some(max_pixels)) = (
        flag(args, "--quality").and_then(|v| v.parse::<f32>().ok()),
        flag(args, "--max-pixels").and_then(|v| v.parse::<u64>().ok()),
    ) else {
        eprintln!("usage: artifact-shelf-server shrink --quality <0-100> --max-pixels <n>");
        return ExitCode::from(2);
    };
    let mut input = Vec::new();
    if let Err(e) = std::io::stdin().lock().read_to_end(&mut input) {
        eprintln!("stdin: {e}");
        return ExitCode::FAILURE;
    }
    match squeeze(&input, quality, max_pixels) {
        Ok(Outcome::Webp(webp)) => match std::io::stdout().lock().write_all(&webp) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("stdout: {e}");
                ExitCode::FAILURE
            }
        },
        Ok(Outcome::Skip(reason)) => {
            eprintln!("{reason}");
            ExitCode::from(SKIP_EXIT)
        }
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

/// `--name <値>` の値。
fn flag<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageFormat, Rgb, RgbImage, Rgba, RgbaImage};

    /// 横 `w`・縦 `h` の、左上だけ赤い画像の png。
    fn png(w: u32, h: u32) -> Vec<u8> {
        let mut img = RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));
        img.put_pixel(0, 0, Rgb([255, 0, 0]));
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, ImageFormat::Png).unwrap();
        out.into_inner()
    }

    fn decoded(webp: &[u8]) -> DynamicImage {
        image::load_from_memory_with_format(webp, ImageFormat::WebP).unwrap()
    }

    #[test]
    fn a_png_becomes_a_webp_of_the_same_size() {
        let Outcome::Webp(webp) = squeeze(&png(64, 32), 60.0, 1_000_000).unwrap() else {
            panic!("縮めなかった");
        };
        assert!(webp.starts_with(b"RIFF") && &webp[8..12] == b"WEBP");
        let img = decoded(&webp);
        assert_eq!((img.width(), img.height()), (64, 32));
    }

    #[test]
    fn too_many_pixels_or_too_long_a_side_is_skipped() {
        assert_eq!(
            squeeze(&png(100, 100), 60.0, 9_999).unwrap(),
            Outcome::Skip(LARGE)
        );
        assert_eq!(
            squeeze(&png(16384, 1), 60.0, u64::MAX).unwrap(),
            Outcome::Skip(LARGE)
        );
    }

    #[test]
    fn an_animated_png_is_skipped() {
        let mut apng = png(4, 4);
        // IHDR（8 + 25 byte）の後ろに acTL を差し込む。
        let at = 8 + 25;
        let mut actl = Vec::new();
        push_chunk_be(&mut actl, b"acTL", &[0, 0, 0, 2, 0, 0, 0, 0]);
        apng.splice(at..at, actl);
        assert!(is_apng(&apng));
        assert_eq!(
            squeeze(&apng, 60.0, u64::MAX).unwrap(),
            Outcome::Skip(ANIMATED)
        );
        assert!(!is_apng(&png(4, 4)));
    }

    /// png の chunk（長さは big endian。crc は見ないので 0）。
    fn push_chunk_be(out: &mut Vec<u8>, fourcc: &[u8; 4], data: &[u8]) {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        out.extend_from_slice(fourcc);
        out.extend_from_slice(data);
        out.extend_from_slice(&[0; 4]);
    }

    #[test]
    fn transparent_pixels_stay_transparent() {
        let mut img = RgbaImage::from_pixel(8, 8, Rgba([0, 0, 255, 255]));
        img.put_pixel(7, 7, Rgba([0, 0, 0, 0]));
        let mut png = Cursor::new(Vec::new());
        img.write_to(&mut png, ImageFormat::Png).unwrap();
        let Outcome::Webp(webp) = squeeze(&png.into_inner(), 60.0, u64::MAX).unwrap() else {
            panic!("縮めなかった");
        };
        assert!(decoded(&webp).color().has_alpha());
    }

    #[test]
    fn broken_bytes_are_an_error() {
        assert!(squeeze(b"\x89PNG\r\n\x1a\nbroken", 60.0, u64::MAX).is_err());
        assert!(squeeze(b"not an image", 60.0, u64::MAX).is_err());
    }

    /// 横 8・縦 4 の JPEG に、EXIF の向き 6（右に 90 度回して見る）を付けた物。
    fn jpeg_turned() -> Vec<u8> {
        let mut out = Cursor::new(Vec::new());
        RgbImage::from_pixel(8, 4, Rgb([10, 200, 10]))
            .write_to(&mut out, ImageFormat::Jpeg)
            .unwrap();
        let mut jpeg = out.into_inner();
        // TIFF（little endian）: 頭・IFD の位置 8・項目 1 つ（0x0112 Orientation、SHORT、1 個、値 6）・次の IFD 無し。
        let mut tiff = b"II*\0\x08\0\0\0\x01\0".to_vec();
        tiff.extend_from_slice(&[0x12, 0x01, 3, 0, 1, 0, 0, 0, 6, 0, 0, 0]);
        tiff.extend_from_slice(&[0; 4]);
        let mut app1 = vec![0xff, 0xe1];
        app1.extend_from_slice(&((2 + 6 + tiff.len()) as u16).to_be_bytes());
        app1.extend_from_slice(b"Exif\0\0");
        app1.extend_from_slice(&tiff);
        jpeg.splice(2..2, app1);
        jpeg
    }

    #[test]
    fn the_exif_orientation_is_applied_to_the_pixels() {
        let Outcome::Webp(webp) = squeeze(&jpeg_turned(), 60.0, u64::MAX).unwrap() else {
            panic!("縮めなかった");
        };
        let img = decoded(&webp);
        assert_eq!((img.width(), img.height()), (4, 8));
    }

    /// 色の空間（profile の頭の byte 16..20）を `space` にした、作り物の ICC profile。
    fn fake_icc(space: &[u8; 4]) -> Vec<u8> {
        let mut icc = b"fake-icc-profile-for-the-test---".to_vec();
        icc[16..20].copy_from_slice(space);
        icc
    }

    /// `icc` を付けた 4×4 の RGB の png。
    fn png_with_icc(icc: &[u8]) -> Vec<u8> {
        use image::ImageEncoder;
        use image::codecs::png::PngEncoder;
        let mut png = Vec::new();
        let mut encoder = PngEncoder::new(&mut png);
        encoder.set_icc_profile(icc.to_vec()).unwrap();
        encoder
            .write_image(&[200; 4 * 4 * 3], 4, 4, image::ExtendedColorType::Rgb8)
            .unwrap();
        png
    }

    #[test]
    fn the_icc_profile_of_a_png_is_kept() {
        let icc = fake_icc(b"RGB ");
        let Outcome::Webp(webp) = squeeze(&png_with_icc(&icc), 60.0, u64::MAX).unwrap() else {
            panic!("縮めなかった");
        };
        let at = webp
            .windows(4)
            .position(|w| w == b"ICCP")
            .expect("ICCP が無い");
        assert_eq!(&webp[at + 8..at + 8 + icc.len()], &icc[..]);
        assert_eq!(decoded(&webp).width(), 4);
    }

    #[test]
    fn a_profile_that_is_not_rgb_is_dropped() {
        for space in [b"GRAY", b"CMYK"] {
            let Outcome::Webp(webp) =
                squeeze(&png_with_icc(&fake_icc(space)), 60.0, u64::MAX).unwrap()
            else {
                panic!("縮めなかった");
            };
            assert!(!webp.windows(4).any(|w| w == b"ICCP"), "{space:?}");
        }
    }

    #[test]
    fn an_opaque_rgba_png_gets_no_alpha_and_16_bit_is_read() {
        let mut out = Cursor::new(Vec::new());
        RgbaImage::from_pixel(8, 8, Rgba([0, 120, 255, 255]))
            .write_to(&mut out, ImageFormat::Png)
            .unwrap();
        let Outcome::Webp(webp) = squeeze(&out.into_inner(), 60.0, u64::MAX).unwrap() else {
            panic!("縮めなかった");
        };
        assert!(!webp.windows(4).any(|w| w == b"ALPH"));
        assert!(!decoded(&webp).color().has_alpha());

        let mut out = Cursor::new(Vec::new());
        image::ImageBuffer::<Rgba<u16>, _>::from_pixel(8, 8, Rgba([0, 30_000, 65_535, 20_000]))
            .write_to(&mut out, ImageFormat::Png)
            .unwrap();
        let Outcome::Webp(webp) = squeeze(&out.into_inner(), 60.0, u64::MAX).unwrap() else {
            panic!("縮めなかった");
        };
        assert!(decoded(&webp).color().has_alpha());
    }

    #[test]
    fn icc_goes_right_after_vp8x_in_either_form() {
        let icc = b"icc-profile";
        // 簡単な形（VP8 だけ）と、透けのある広げた形（VP8X・ALPH・VP8）。
        let Outcome::Webp(simple) = squeeze(&png(8, 4), 60.0, u64::MAX).unwrap() else {
            panic!();
        };
        assert_eq!(&simple[12..16], b"VP8 ");
        let mut clear = RgbaImage::from_pixel(8, 4, Rgba([0, 0, 255, 255]));
        clear.put_pixel(0, 0, Rgba([0, 0, 0, 0]));
        let alpha = encode(DynamicImage::ImageRgba8(clear), 60.0).unwrap();
        assert_eq!(&alpha[12..16], b"VP8X");
        for webp in [simple, alpha] {
            let out = with_icc(&webp, icc, 8, 4).unwrap();
            assert_eq!(&out[12..16], b"VP8X");
            assert_eq!(out[20] & VP8X_ICC, VP8X_ICC);
            assert_eq!(&out[24..27], &[7, 0, 0]);
            assert_eq!(&out[27..30], &[3, 0, 0]);
            assert_eq!(&out[30..34], b"ICCP");
            assert_eq!(&out[38..38 + icc.len()], icc);
            assert_eq!(
                u32::from_le_bytes(out[4..8].try_into().unwrap()) as usize,
                out.len() - 8
            );
            // 足した物も読める。
            assert_eq!(decoded(&out).width(), 8);
        }
    }
}

#!/usr/bin/env perl
# Mach-O の実行 file の頭（load command）を読み、形と、つながる library を出す。ci/check-cli.sh が呼ぶ。
# release に付ける CLI（macOS・arm64）は Linux の runner で作るので、macOS の otool・file の代わりにこれで見る。
# 出す行:
#   kind: Mach-O 64-bit executable arm64   （そうでなければ、見えた値をそのまま）
#   minos: <バージョン>                            （LC_BUILD_VERSION の、動く macOS の下限）
#   codesign: yes|no                       （LC_CODE_SIGNATURE があるか。arm64 の macOS は、署名の無い binary を動かさない）
#   dylib: <path>                          （つながる library。1 つに 1 行）
# 使い方: ci/macho-info.pl <binary>
use strict;
use warnings;

my $path = shift or die "使い方: ci/macho-info.pl <binary>\n";
open(my $fh, '<:raw', $path) or die "開けない: $path: $!\n";
my $data = do { local $/; <$fh> };
close $fh;

length($data) >= 32 or die "短すぎる: $path\n";
my ($magic, $cpu, $sub, $ftype, $ncmds) = unpack('V V V V V', substr($data, 0, 20));
if ($magic != 0xfeedfacf) {
    printf "kind: not a 64-bit Mach-O (magic 0x%08x)\n", $magic;
    exit 0;
}
my %cpus = (0x0100000c => 'arm64', 0x01000007 => 'x86_64');
my $cpuname = $cpus{$cpu} // sprintf('cpu 0x%x', $cpu);
my $kind = $ftype == 2 ? 'executable' : "filetype $ftype";
print "kind: Mach-O 64-bit $kind $cpuname\n";

my $off = 32;
my $sign = 'no';
my @libs;
for (1 .. $ncmds) {
    my ($cmd, $size) = unpack('V V', substr($data, $off, 8));
    die "load command が壊れている\n" if !$size || $off + $size > length($data);
    if ($cmd == 0xc || $cmd == 0x80000018 || $cmd == 0x8000001f) {    # LC_LOAD_DYLIB・LC_LOAD_WEAK_DYLIB・LC_REEXPORT_DYLIB
        my $name_off = unpack('V', substr($data, $off + 8, 4));
        my $name = substr($data, $off + $name_off, $size - $name_off);
        $name =~ s/\0.*//s;
        push @libs, $name;
    } elsif ($cmd == 0x1d) {                                             # LC_CODE_SIGNATURE
        $sign = 'yes';
    } elsif ($cmd == 0x32) {                                             # LC_BUILD_VERSION
        my $minos = unpack('V', substr($data, $off + 12, 4));
        printf "minos: %d.%d\n", $minos >> 16, ($minos >> 8) & 0xff;
    }
    $off += $size;
}
print "codesign: $sign\n";
print "dylib: $_\n" for @libs;

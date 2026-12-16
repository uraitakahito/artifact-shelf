// 文書の本を、本物の browser で見る。build と訳の検査（ci/docs-build.sh・ci/docs-po.sh）では見えない、
// docs/theme/site.js が足す物（検索の枠・言葉の切り替え）と、図（Mermaid）が描けるかと、DB のページ（Archify）が開くかを見る。
import { expect, test, type Page } from '@playwright/test';

/** 目次（docs/src/SUMMARY.md）の章。章を足したら、ここにも足す（下の試験が、目次と合っているかを見る）。 */
const CHAPTERS = ['index', 'run', 'cli', 'api', 'glossary', 'development', 'release', 'db'];
/** 図（Mermaid）のある章。図を足したら、ここにも足す。 */
const FIGURES = ['index'];
/** DB のページ（docs/figures/ の Archify の explainer）の、表ごとのパネルの id。 */
const TABLES = ['pages', 'pages_fts', 'removed', 'files', 'files_removed', 'senders', 'page_targets'];
const LANGS = [
  { lang: 'ja', root: '/' },
  { lang: 'en', root: '/en/' },
];

// mdBook の script（book.js）は、ページを去る時の受け口（unload）を使う。新しい Chromium はこれを止めて、
// console に知らせを出す。本の動きには関わらず、この repo では直せない（mdBook の側の物）ので、この 1 つだけ除く。
const KNOWN = ['Permissions policy violation: unload is not allowed in this document.'];

function collectErrors(page: Page): string[] {
  const errors: string[] = [];
  page.on('console', (message) => {
    if (message.type() === 'error' && !KNOWN.includes(message.text())) errors.push(message.text());
  });
  page.on('pageerror', (error) => errors.push(String(error)));
  return errors;
}

/** 検索の枠を開いて語を入れ、当たった章の link を返す。 */
async function search(page: Page, word: string) {
  const dialog = page.locator('dialog.search-dialog');
  if (!(await dialog.isVisible())) await page.locator('button.search-open').click();
  await expect(dialog).toBeVisible();
  const input = dialog.locator('input');
  await input.fill(word);
  // 結果は少し遅れて替わる。この語の結果になったのを待つ（前の語の結果を読まない）。
  await expect(dialog.locator('.pagefind-ui__message')).toContainText(word);
  // 上の字は、探している間（結果の一覧がまだ無い）と、各行の中身を読んでいる間（行は仮の字で、link が無い）にも出る。
  // 行の中身は別々に届くので、みな届くのを待つ。待たないと、初めの link が、1 位の当たりでなく、先に届いた行になる（AI-93）。
  await expect(dialog.locator('.pagefind-ui__results')).toBeAttached();
  await expect(dialog.locator('.pagefind-ui__loading')).toHaveCount(0);
  return dialog.locator('.pagefind-ui__result-link');
}

for (const { lang, root } of LANGS) {
  test(`${lang}: どの章も開き、言葉が合っていて、console に誤りが無い`, async ({ page }) => {
    const errors = collectErrors(page);
    // 目次に出る章が、上の一覧と同じ。
    // toc.html は枠の中に出す用のページなので、browser では開かず、中の link だけを読む。
    const toc = await (await page.request.get(`${root}toc.html`)).text();
    const listed = [...new Set([...toc.matchAll(/href="([a-z-]+)\.html"/g)].map((found) => found[1]))].sort();
    expect(listed).toEqual([...CHAPTERS].sort());
    for (const chapter of CHAPTERS) {
      await page.goto(`${root}${chapter}.html`);
      await expect(page.locator('html')).toHaveAttribute('lang', lang);
      await expect(page.locator('main h1').first()).toBeVisible();
    }
    expect(errors).toEqual([]);
  });

  for (const chapter of FIGURES) {
    test(`${lang}: ${chapter} の図（Mermaid）が描ける`, async ({ page }) => {
      const errors = collectErrors(page);
      await page.goto(`${root}${chapter}.html`);
      const figures = page.locator('pre.mermaid');
      await expect(figures).not.toHaveCount(0);
      for (const figure of await figures.all()) {
        // 描けると、塊の中が svg に替わる。構文の誤りは、誤りの絵（class に error）になる。
        await expect(figure.locator('svg')).toBeVisible();
        await expect(figure.locator('svg[aria-roledescription="error"]')).toHaveCount(0);
      }
      expect(errors).toEqual([]);
    });
  }

  test(`${lang}: DB の章から DB のページ（Archify）へ行け、図と表ごとのパネルがある`, async ({ page }) => {
    const errors = collectErrors(page);
    await page.goto(`${root}db.html`);
    await page.locator('main a[href="figures/db.html"]').first().click();
    await expect(page).toHaveURL(new RegExp(`${root}figures/db\\.html$`));
    await expect(page.locator('html')).toHaveAttribute('lang', lang);
    // 表どうしの結びの図（ERD）に、表がみな描けている。
    for (const table of TABLES) {
      await expect(page.locator(`#relations svg [data-node-id="${table}"]`).first(), table).toBeVisible();
    }
    // 表ごとのパネルと、ほかの表のパネル。
    for (const id of [...TABLES, 'others']) {
      await expect(page.locator(`section#${id}`), id).toHaveCount(1);
    }
    expect(errors).toEqual([]);
  });

  // ページの中の ERD は、読める大きさの字のまま、パネルの幅に収まる。Archify の reader が、収まらない時に
  // data-diagram-fit を insufficient にして「拡大表示で見て」の注意を出す。よくある画面の幅で、それが出ない。
  for (const width of [1280, 1440, 1920]) {
    test(`${lang}: DB のページの ERD が、幅 ${width}px の画面に収まる`, async ({ page }) => {
      await page.setViewportSize({ width, height: 900 });
      await page.goto(`${root}figures/db.html`);
      const preview = page.locator('#relations .diagram-preview').first();
      await expect(preview).toHaveAttribute('data-diagram-fit', 'fit');
      await expect(page.locator('#relations .diagram-fit-status').first()).toBeHidden();
    });
  }
}

test('検索: DB のページの中の語が、それぞれの言葉の本の DB のページに当たる', async ({ page }) => {
  // 「影の表」「shadow tables」は、DB のページ（pages_fts のパネル）にしか無い語。
  for (const { root, word } of [
    { root: '/', word: '影' },
    { root: '/en/', word: 'shadow' },
  ]) {
    await page.goto(`${root}index.html`);
    const hits = await search(page, word);
    await expect(hits.first(), word).toBeVisible();
    const hrefs = await hits.evaluateAll((links) => links.map((link) => link.getAttribute('href')!));
    expect(hrefs.some((href) => href.includes(`${root}figures/db.html`)), `${word}: ${hrefs}`).toBe(true);
  }
});

test('ja: 検索の枠が開き、日本語の語が章に当たる。無い語は当たらない', async ({ page }) => {
  await page.goto('/index.html');
  for (const word of ['置き場', 'バックアップ', '起こす']) {
    const hits = await search(page, word);
    await expect(hits.first(), word).toBeVisible();
    // 日本語の本の検索は、日本語の章だけを出す。
    for (const href of await hits.evaluateAll((links) => links.map((link) => link.getAttribute('href')!))) {
      expect(href).not.toContain('/en/');
    }
  }
  // 本に無い語（英字の並びは、頭の字が合う語に当たることがあるので、漢字の語で見る）。
  const none = await search(page, '鸚鵡');
  await expect(none).toHaveCount(0);
});

test('ja: 「/」のキーでも検索の枠が開く。当たった章へ行ける', async ({ page }) => {
  await page.goto('/index.html');
  await page.locator('main').press('/');
  await expect(page.locator('dialog.search-dialog')).toBeVisible();
  const hits = await search(page, 'DB のバックアップ');
  // 行き先は、押した当たりの link と比べる（URL の形だけを見ると、移る前の /index.html にも合ってしまう）。
  const href = (await hits.first().getAttribute('href'))!;
  await hits.first().click();
  await expect(page).toHaveURL(href);
  await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
});

test('en: 英語の語が英語の章に当たる。日本語の語は当たらない', async ({ page }) => {
  await page.goto('/en/index.html');
  for (const word of ['backup', 'restore']) {
    const hits = await search(page, word);
    await expect(hits.first(), word).toBeVisible();
    for (const href of await hits.evaluateAll((links) => links.map((link) => link.getAttribute('href')!))) {
      expect(href).toContain('/en/');
    }
  }
  const none = await search(page, '置き場');
  await expect(none).toHaveCount(0);
});

test('言葉の切り替え: 同じ章の、もう一方の言葉へ移る', async ({ page }) => {
  await page.goto('/run.html');
  await page.locator('a.lang-link[lang="en"]').click();
  await expect(page).toHaveURL(/\/en\/run\.html$/);
  await expect(page.locator('html')).toHaveAttribute('lang', 'en');
  // 今の言葉への link は出ない。
  await expect(page.locator('a.lang-link')).toHaveCount(1);
  await page.locator('a.lang-link[lang="ja"]').click();
  await expect(page).toHaveURL(/\/run\.html$/);
  await expect(page).not.toHaveURL(/\/en\//);
  await expect(page.locator('html')).toHaveAttribute('lang', 'ja');
});

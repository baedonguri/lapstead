# Website

One static page per language, for [baedonguri.github.io/lapstead](https://baedonguri.github.io/lapstead/). Everything to read is in the HTML, so search engines and AI find it without running scripts.

```sh
cd website
npm ci
npm start   # builds dist/ and shows it on http://localhost:8123
```

## Where things are

- **Words:** `src/text.mjs`, all languages. `src/page.mjs` puts them into HTML, `sitemap.xml` and `llms.txt`.
- **Desks:** `src/stage.js` moves everything with three.js, `src/desk.js`, `src/cord.js` and `src/kit.js` make the things on the desks, and `src/places.js` has the colors and the window positions. Without WebGL each place shows a picture instead, and with reduced motion nothing flies.
- **The desk of a link:** an address with `#desk=` shows that desk in place of the others. `src/desk-code.js` reads it by the same rules as the app and is tested with the same links (`npx vitest run website` in the folder above), and `src/shared.js` sets the displays on the desk. `node tools/icons.mjs` writes the app icons in `src/icons.json` again after a change to `crates/core/src/known_apps.txt`.
- **Pictures of the desks:** `npm run pictures` takes them again after a change to the desks, `tools/pictures.mjs`.
- **Films of the app:** `npm run films` films the features again after a change to the app, `tools/films.mjs`, and makes the pictures at the top of the two READMEs from them. What happens on the displays is drawn, in `tools/film/desk.js`. Both files say what has to run for it, and `npx playwright install chromium` gets the browser once.
- **Installation:** `src/drawings.mjs` draws what to press for the first start.
- **Comparison:** the rows are in `src/text.mjs` and the apps in `src/page.mjs`. Check the official pages again before changing it, and change the month in its note.
- **Guides:** pages that answer one search each, `src/guides.mjs`. `src/guide.mjs` puts them into HTML, and the home page, `sitemap.xml` and `llms.txt` link to them. Answer the question first, and say what Lapstead does not do.
- **What a page may load:** `policy` in `src/page.mjs`, only files of the site itself. Put styles into `src/style.css` and scripts into files.
- **A new language:** an entry in `src/text.mjs`, then `npm run pictures` and `npm run films`. The font has Latin and Korean letters; another script needs its own part in `build.mjs`.

## Publishing

A push to `main` that changes this folder builds the site and puts it on GitHub Pages. Nothing is published while the repository is private.

Set up once, after the repository and the first release are public:

1. In the repository's settings, under Pages, choose **GitHub Actions** as the source.
2. Run the Website workflow on the Actions page.
3. Give the address of `sitemap.xml` to [Google Search Console](https://search.google.com/search-console) and [Bing Webmaster Tools](https://www.bing.com/webmasters).

With a domain of its own, change `url` in `build.mjs`. Only then do search engines read `robots.txt`, which has to be at the root of a host.

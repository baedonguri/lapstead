/** What the page does: the desk and its state, the language menu, and the films of the features. */
import { createStage } from "./stage.js";
import { MARK } from "./desk-code.js";
import { APPS, PLACES } from "./places.js";
const $ = (s, el = document) => el.querySelector(s),
  $$ = (s, el = document) => [...el.querySelectorAll(s)];
const t = JSON.parse($("#words").textContent),
  root = document.documentElement;
const say = (key, n, words = t) => ((n === 1 && words[key + "1"]) || words[key]).replace("#", n);
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;

/* The desk of a link takes the place of the others. */
const isShared = location.hash.startsWith(MARK),
  shared = isShared && (await import("./shared.js")).shared(location.hash);
if (isShared) {
  const { desk } = t;
  if (shared) {
    const [displays, windows] = ["displays", "windows"].map((key) => say(key, shared[key], desk));
    $("#what").textContent = desk.what.replace("{displays}", displays).replace("{windows}", windows);
    $("#apps").textContent = shared.names.join(", ");
    $("#stage").setAttribute("aria-label", desk.label);
    $("#take").hidden = $("#needs").hidden = false;
    // iPads say that they are Macs, but nobody touches a Mac.
    const isMac = navigator.platform.startsWith("Mac") && !navigator.maxTouchPoints;
    const open = $("#open"),
      send = $("#send");
    open.hidden = !isMac;
    open.href = `lapstead://open${location.hash}`;
    send.hidden = isMac;
    send.addEventListener("click", async () => {
      const url = location.href;
      if (navigator.share) return navigator.share({ url }).catch(() => {}); // Closed without choosing anyone.
      await navigator.clipboard.writeText(url);
      send.textContent = desk.copied;
    });
  } else {
    root.classList.add("broken");
    $("#desk h2").textContent = desk.broken;
    $("#what").textContent = desk.why;
  }
  // The other languages show the same desk.
  for (const a of $$(".lang a")) a.hash = location.hash;
}
// Another link in the same tab.
addEventListener("hashchange", (e) => {
  if (location.hash.startsWith(MARK) && location.hash !== new URL(e.oldURL).hash) location.reload();
});

/* The desks. Without WebGL the page keeps its colours, its words and a picture of the desk. */
if (!isShared || shared) {
  const canvas = $("#stage"),
    panel = $(".state"),
    main = $("#do"),
    { plan, apps } = shared || { plan: PLACES, apps: APPS },
    order = Object.keys(plan),
    sections = order.map((id) => $(`#${id}`)),
    says = sections.map((s) => $(".say", s));
  let stage,
    // The windows of a link come flying in, and are not out of place before that.
    isSet = !shared,
    now = { place: order[0], state: "off", away: 0 };
  const show = (s) => {
    now = s;
    if (s.place === "home") {
      const n = s.state === "home" ? s.away : 0;
      const [title, detail] = t[s.state];
      panel.dataset.is = n ? "moved" : s.state;
      $("#state").textContent = title;
      $("#detail").textContent = n ? say("moved", n) : detail;
      main.textContent = n ? say("restore", n) : s.state === "off" ? t.plug : t.unplug;
      main.classList.toggle("line", s.state !== "off" && !n);
      main.disabled = s.state === "mess";
    }
    for (const id of order.filter((id) => id !== "home")) {
      const again = $(".again", $(`#${id}`)),
        n = isSet && s.place === id ? s.away : 0;
      again.hidden = !n;
      if (n) again.textContent = say("restore", n);
    }
  };
  try {
    stage = createStage(canvas, { plan, apps, still, offText: t.screen, onChange: show });
    root.classList.add("live");
  } catch (e) {
    // oxlint-disable-next-line no-console -- Says why there is a picture instead of the desk.
    console.warn("No 3D here:", e.message);
    root.classList.add("flat");
  }
  if (stage) {
    main.addEventListener("click", () =>
      now.state === "off" ? stage.connect() : now.away ? stage.restore() : stage.disconnect(),
    );
    $$(".again").forEach((b) => b.addEventListener("click", () => stage.restore()));
    const smooth = (k) => k * k * (3 - 2 * k),
      clamp = (v) => Math.min(1, Math.max(0, v));
    let rests;
    // Every place rests while its words are read; the turn happens between them.
    const scroll = () => {
      const h = innerHeight,
        tops = sections.map((s) => s.getBoundingClientRect().top);
      let p = 0;
      for (const top of tops.slice(1)) p += smooth(clamp((0.8 * h - top) / (0.62 * h)));
      const shift = -Math.min(
        Math.max(0, canvas.clientHeight - h),
        Math.max(0, -sections[0].getBoundingClientRect().top),
      );
      canvas.style.transform = shift ? `translateY(${shift}px)` : "";
      // Words show while their place is in front and once they have come to rest, so they never cross a desk or stand on
      // the wrong hue.
      says.forEach((el, i) => {
        const way = i ? el.getBoundingClientRect().top - rests[i] : 0;
        el.style.opacity = Math.min(clamp((0.2 - Math.abs(p - i)) / 0.12), clamp(1 - way / (0.06 * h)));
      });
      const calm = clamp(1 - (-tops[0] - Math.max(0, canvas.clientHeight - h)) / (0.16 * h));
      panel.style.opacity = calm;
      panel.style.visibility = calm ? "" : "hidden";
      stage.go(p);
      const seen = sections.at(-1).getBoundingClientRect().bottom > 0;
      stage.show(seen);
      canvas.style.visibility = seen ? "" : "hidden";
      root.style.setProperty("--now", plan[order[Math.round(p)]].hue.bg);
    };
    const fit = () => {
      // Without the scroll bar, so that both margins are the same.
      const w = canvas.clientWidth,
        tall = w / innerHeight < 1;
      // On a small phone the first place is taller than the window, and its desk scrolls along.
      canvas.style.height = tall && sections[0].offsetHeight > innerHeight + 100 ? `${sections[0].offsetHeight}px` : "";
      const h = canvas.clientHeight,
        { top, left } = says[0].getBoundingClientRect(),
        page = sections[0].getBoundingClientRect().top,
        right = w - left;
      rests = says.map((el) => parseFloat(getComputedStyle(el).top));
      if (tall) {
        // Below the words, and exactly as wide as the page.
        const box = (from, to) => ({ left, top: from, right, bottom: to });
        stage.fit(w, h, {
          desk: box(says[0].getBoundingClientRect().bottom - page + 24, sections[0].offsetHeight - 24),
          home: box(says[0].getBoundingClientRect().bottom - page, panel.getBoundingClientRect().top - page),
          office: box(0.38 * h, 0.88 * h),
          laptop: box(0.36 * h, 0.9 * h),
        });
        panel.style.marginLeft = "";
      } else {
        // Beside the words. The desks end as far from the right edge of the window as the words begin from the left one.
        const box = (from, y) => ({
          left: left + from * (right - left),
          top: top - page,
          right,
          bottom: h - 48,
          x: 1,
          y,
        });
        const [first] = stage.fit(w, h, {
          desk: box(0.36, 0.6),
          home: box(0.16, 1),
          office: box(0.2, 0.5),
          laptop: box(0.4, 0.5),
        });
        panel.style.marginLeft = `${(first.left + first.right - panel.offsetWidth) / 2 - left}px`;
      }
      scroll();
    };
    addEventListener("scroll", scroll, { passive: true });
    addEventListener("resize", fit);
    document.addEventListener("visibilitychange", () => (document.hidden ? stage.show(false) : scroll()));
    fit();
    void document.fonts.ready.then(fit);
    if (shared)
      setTimeout(
        () => {
          isSet = true;
          stage.restore();
        },
        still ? 0 : 700,
      );
  } else {
    panel.hidden = true;
  }
}

/* The language menu closes like any menu: with Escape or a press elsewhere. */
{
  const menu = $(".lang");
  document.addEventListener("pointerdown", (e) => {
    if (!menu.contains(e.target)) menu.open = false;
  });
  menu.addEventListener("keydown", (e) => {
    if (e.key === "Escape" && menu.open) {
      menu.open = false;
      $("summary", menu).focus();
    }
  });
  menu.addEventListener("focusout", (e) => {
    if (e.relatedTarget && !menu.contains(e.relatedTarget)) menu.open = false;
  });
}

/* One film of the app at a time: the one of the chosen feature, or on a phone the one on the screen. */
{
  const icons = { play: "M8 5v14l12-7z", pause: "M7 5h4v14H7zM14 5h4v14h-4z" };
  const films = $$(".tour .film").map((box) => {
    const button = $("button", box),
      film = Object.assign(document.createElement("video"), { muted: true, loop: true, playsInline: true });
    film.preload = "none";
    film.setAttribute("aria-hidden", "true");
    film.src = button.dataset.film;
    $("img", box).after(film);
    const label = () => {
      const does = film.paused ? "play" : "pause";
      button.innerHTML = `<svg viewBox="0 0 24 24" width="18" height="18" fill="currentColor" aria-hidden="true"><path d="${icons[does]}"/></svg>`;
      button.setAttribute("aria-label", t[does]);
    };
    for (const event of ["play", "pause"]) film.addEventListener(event, label);
    label();
    button.hidden = false;
    const it = { box, film, seen: false, wanted: !still };
    button.addEventListener("click", () => {
      it.wanted = film.paused;
      run();
    });
    return it;
  });
  const run = () => {
    for (const { box, film, seen, wanted } of films) {
      // A browser that saves power may refuse. The picture stays then, and the button still plays it.
      if (wanted && seen && getComputedStyle(box).visibility === "visible") film.play().catch(() => {});
      else film.pause();
    }
  };
  const look = new IntersectionObserver(
    (changes) => {
      for (const { target, isIntersecting } of changes) films.find((f) => f.box === target).seen = isIntersecting;
      run();
    },
    { threshold: 0.5 },
  );
  for (const { box } of films) look.observe(box);
  $$(".tour h3 button").forEach((b, i, all) =>
    b.addEventListener("click", () => {
      all.forEach((x, n) => {
        x.setAttribute("aria-pressed", n === i);
        x.closest("li").classList.toggle("on", n === i);
      });
      films[i].film.currentTime = 0;
      run();
    }),
  );
}

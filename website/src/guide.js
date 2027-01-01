/** Plays the film of a guide while it is on the screen, unless the person asked for less motion. */
if (!matchMedia("(prefers-reduced-motion: reduce)").matches) {
  const look = new IntersectionObserver((changes) => {
    for (const { target, isIntersecting } of changes) {
      // A browser that saves power may refuse. The controls still play it.
      if (isIntersecting) target.play().catch(() => {});
      else target.pause();
    }
  });
  for (const film of document.querySelectorAll("video")) look.observe(film);
}

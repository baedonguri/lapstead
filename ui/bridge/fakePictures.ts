/** Drawn pictures for the sample data, by the path of the file they stand for. */
const COLORS: Record<string, [sky: string, light: string, far: string, near: string]> = {
  "/Pictures/Dawn.jpg": ["#27406e", "#f7cf9f", "#7b6a93", "#262b52"],
  "/Pictures/Sea.heic": ["#7cc4ea", "#fdf3dc", "#1f86b4", "#0f5a86"],
  "/Pictures/Forest.jpg": ["#cfe3cf", "#a9cdb0", "#3b7356", "#1d4c3a"],
};

export const PICTURES = Object.keys(COLORS);

export function fakePicture(file: string): string | null {
  const colors = COLORS[file];
  if (!colors) return null;
  const [sky, light, far, near] = colors;
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1600 1000" preserveAspectRatio="xMidYMid slice">
    <linearGradient id="s" x2="0" y2="1"><stop stop-color="${sky}"/><stop offset="1" stop-color="${light}"/></linearGradient>
    <rect width="1600" height="1000" fill="url(#s)"/>
    <path d="M0 640 260 430 470 600 760 350 1010 610 1240 470 1600 690V1000H0Z" fill="${far}"/>
    <path d="M0 880 400 760 800 880 1200 770 1600 870V1000H0Z" fill="${near}"/>
  </svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

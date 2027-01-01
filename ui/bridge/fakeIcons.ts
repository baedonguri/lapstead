import {
  siDiscord,
  siFigma,
  siApplemusic,
  siGooglechrome,
  siImessage,
  siIterm2,
  siNotion,
  siObsidian,
  siSafari,
  siSpotify,
  siZedindustries,
} from "simple-icons";

const ICONS = {
  chrome: siGooglechrome,
  zed: siZedindustries,
  notion: siNotion,
  iterm: siIterm2,
  spotify: siSpotify,
  figma: siFigma,
  discord: siDiscord,
  obsidian: siObsidian,
  "com.apple.Safari": siSafari,
  "com.apple.MobileSMS": siImessage,
  "com.apple.Music": siApplemusic,
};

/** Stand-ins for the real macOS icons, which only the app can read. */
export function fakeIcon(bundleId: string): string | null {
  if (!Object.hasOwn(ICONS, bundleId)) return null;
  const icon = ICONS[bundleId as keyof typeof ICONS];
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><rect x="4" y="4" width="56" height="56" rx="13" fill="#${icon.hex}"/><path transform="translate(17 17) scale(1.25)" fill="#fff" d="${icon.path}"/></svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

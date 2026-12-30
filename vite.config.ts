import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

/**
 * Radix Themes repeats every size and margin for five widths of the window. The app sets none by width, and
 * those rules are half of all its styles.
 */
const withoutWidths = {
  postcssPlugin: "without-widths",
  AtRule: {
    media: (rule: { params: string; remove: () => void }) => {
      if (/^\(min-width: \d+px\)$/.test(rule.params)) rule.remove();
    },
  },
};

export default defineConfig({
  plugins: [react()],
  css: { postcss: { plugins: [withoutWidths] } },
  clearScreen: false,
  server: { port: 5173, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/crates/**", "**/target/**"] } },
  build: { target: "safari17" },
});

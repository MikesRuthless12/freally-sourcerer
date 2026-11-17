import type { Config } from "tailwindcss";

// PRD §9: tokens drive every color; Tailwind utilities map to CSS custom properties, which are
// Sourcerer's names over the Freally UI kit's (src/theme/tokens.shared.css). The theme store always
// writes <html data-theme>; System is resolved there, never by a colour-scheme media query.
export default {
  content: ["./index.html", "./src/**/*.{ts,svelte,html}"],
  darkMode: ["class", '[data-theme="dark"]'],
  theme: {
    extend: {
      colors: {
        canvas: "var(--bg-canvas)",
        surface: "var(--bg-surface)",
        "surface-2": "var(--bg-surface-2)",
        primary: "var(--text-primary)",
        secondary: "var(--text-secondary)",
        border: "var(--border)",
        "accent-orange": "var(--accent-orange)",
        "accent-cyan": "var(--accent-cyan)",
        "accent-violet": "var(--accent-violet)",
        success: "var(--success)",
        warning: "var(--warning)",
        danger: "var(--danger)",
        "lens-filename": "var(--lens-filename)",
        "lens-content": "var(--lens-content)",
        "lens-audio": "var(--lens-audio)",
        "lens-similarity": "var(--lens-similarity)"
      },
      spacing: {
        "row-compact": "var(--row-height-compact)",
        "row-comfortable": "var(--row-height-comfortable)",
        "lens-gap": "var(--lens-section-gap)"
      },
      borderRadius: {
        row: "var(--result-row-radius)"
      }
    }
  },
  plugins: []
} satisfies Config;

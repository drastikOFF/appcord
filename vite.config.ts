import { defineConfig } from "vite";

export default defineConfig({
    clearScreen: false,
    // The content policy forbids inlined fonts.
    build: { assetsInlineLimit: 0 },
    server: {
        port: 1420,
        strictPort: true,
        watch: { ignored: ["**/src-tauri/**"] },
    },
});

import tailwindcss from "@tailwindcss/vite";
import solid from "@solidjs/vite-plugin";
import { defineConfig } from "vite";

// `npm run dev` talks to a server run locally (see ../README.md).
const server = process.env.TELEMETRY ?? "http://127.0.0.1:8088";

export default defineConfig({
  plugins: [solid(), tailwindcss()],
  // The game's fonts and data are outside this folder.
  server: { fs: { allow: ["../.."] }, proxy: { "/v1": { target: server, ws: true }, "^/duel/": server, "/logs": server } },
  // Nothing inlined as data: the server's policy only allows its own files.
  build: { assetsInlineLimit: 0, target: "es2022", modulePreload: { polyfill: false } },
});

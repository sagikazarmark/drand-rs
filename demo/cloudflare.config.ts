import { defineConfig } from "cf/config";

export default defineConfig({
  worker: {
    name: "drand-rs-demo",
    compatibilityDate: "2026-12-19",
    previewUrls: true,
    assets: {
      notFoundHandling: "single-page-application",
    },
  },
});

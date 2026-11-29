"use client";

import { useEffect } from "react";
import { Landing } from "@/components/Landing";
import { initThumbnailWasm } from "@/lib/wasmThumbnail";

/** The landing page is the entry point; the editor lives at /studio. */
export default function Page() {
  /* warm the Rust compute core while the visitor reads the page */
  useEffect(() => { void initThumbnailWasm(); }, []);
  return <Landing />;
}

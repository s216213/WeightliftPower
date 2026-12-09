import type { NextConfig } from "next";

const nextConfig: NextConfig = {
  // Obraz Docker multi-stage na OCI: `next start` z .next/standalone.
  output: "standalone",
  reactStrictMode: true,
};

export default nextConfig;

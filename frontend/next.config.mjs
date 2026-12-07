// All /api/* calls from the browser are proxied to the Rust backend,
// so the frontend and the API share one origin (no CORS needed).
const backend = process.env.BACKEND_URL || 'http://127.0.0.1:8080';

/** @type {import('next').NextConfig} */
const nextConfig = {
  reactStrictMode: true,
  async rewrites() {
    return [{ source: '/api/:path*', destination: `${backend}/api/:path*` }];
  },
};

export default nextConfig;

// SPDX-License-Identifier: Apache-2.0 OR MIT

// Runs only for /404 and /404/ (assets.run_worker_first in wrangler.jsonc).
// The site publishes its 404 page at 404/index.html, and the deploy step
// copies it to the root 404.html; static assets would serve either at
// /404 or /404/ with a 200 status, which search engines report as a soft
// 404. Every other path is served by static assets alone, and a missing
// one gets 404.html with a 404 status (not_found_handling).
export default {
  async fetch(request, env) {
    const page = await env.ASSETS.fetch(new URL("/404", request.url));
    return new Response(page.body, { status: 404, headers: page.headers });
  },
};

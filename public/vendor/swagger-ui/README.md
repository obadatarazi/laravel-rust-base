# Vendored Swagger UI

Files copied unchanged from the npm package `swagger-ui-dist` **5.36.0** (Apache-2.0, see
`LICENSE` and `NOTICE`), so `/docs` works without a CDN.

- Tarball: https://registry.npmjs.org/swagger-ui-dist/-/swagger-ui-dist-5.36.0.tgz
- Integrity (npm `dist.integrity`, checked when vendored):
  `sha512-Lt6/Kb0gXmLdiabLhvso4VdJP9V7qJWB0zh0gzeXUV3+CMOTzMmvpJRSXN7EAjfwixwmoi9ezDbLHiexC7lA9A==`

Copied: `swagger-ui-bundle.js` (+ its `.LICENSE.txt`), `swagger-ui.css`, `favicon-32x32.png`,
`LICENSE`, `NOTICE`. The page that loads them is `resources/views/docs.html`; the startup script
is `public/js/swagger-init.js`.

To upgrade: download the new tarball, check its integrity against
`https://registry.npmjs.org/swagger-ui-dist/latest`, replace these files, update the version
above.

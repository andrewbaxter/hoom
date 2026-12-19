{
  const g = /** @type {any} */ (globalThis);
  if (g.browser == null) {
    g.browser = g.chrome;
  }
}

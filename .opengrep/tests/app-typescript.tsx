export function Demo({ html }: { html: string }) {
  const el = document.body;
  // ruleid: maalah-app-no-raw-html
  const a = <div dangerouslySetInnerHTML={{ __html: html }} />;
  // ruleid: maalah-app-no-raw-html
  el.innerHTML = html;
  // ruleid: maalah-app-no-dynamic-code
  eval("1 + 1");
  // ruleid: maalah-app-no-dynamic-code
  const f = new Function("return 1");
  // ruleid: maalah-app-no-network
  fetch("https://example.com");
  // ruleid: maalah-app-no-network
  const s = new WebSocket("wss://example.com");
  // ok: maalah-app-no-raw-html
  const b = <div>{html}</div>;
  return [a, b, f, s];
}

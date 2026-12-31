// What all pages share: who is in, what the server says, and how to talk to it.

export const app = $state({ in: null, ready: true, lost: false, back: 0, page: "overview", name: "", look: false, second: undefined });

export const titles = { anthropic: "Anthropic", openai: "OpenAI", openrouter: "OpenRouter", gemini: "Gemini", groq: "Groq", mistral: "Mistral", deepseek: "DeepSeek", xai: "xAI", together: "Together", ollama: "Ollama", other: "My own server" };

const pages = ["overview", "sites", "ai", "safety", "users"];
const read = () => {
  const p = location.hash.slice(1);
  app.page = pages.includes(p) ? p : "overview";
};
addEventListener("hashchange", read);
read();

/** Ask the server. An answer that is not good is an Error with its text. */
export async function ask(method, path, body) {
  let r;
  let text;
  try {
    r = await fetch(`/api${path}`, {
      method,
      headers: { "x-nginr": "ui", ...(body && { "content-type": "application/json" }) },
      body: body && JSON.stringify(body),
      credentials: "same-origin",
      signal: AbortSignal.timeout(60000),
    });
    text = await r.text();
  } catch {
    app.lost = true;
    throw new Error("The server can not be reached.");
  }
  // pages load again when `back` changes
  if (app.lost) [app.lost, app.back] = [false, app.back + 1];
  let v = {};
  try {
    v = JSON.parse(text);
  } catch {
    if (r.ok) throw new Error("The server sent something else than an answer.");
  }
  if (r.status === 401 && path !== "/login") app.in = false;
  if (!r.ok) throw Object.assign(new Error(v.error ?? `The server answered ${r.status}.`), { code: v.code });
  return v;
}

export const named = (path, name) => `${path}?name=${encodeURIComponent(name)}`;

export async function session() {
  const s = await ask("GET", "/session");
  // an older nginr knows nothing of codes and does not say
  [app.ready, app.name, app.look, app.second] = [s.ready, s.name ?? "", !!s.look, s.second];
  app.in = s.in;
}

/** Words of a field where commas and spaces separate. */
export const words = (s) => s.split(/[\s,]+/).filter(Boolean);

const whole = new Intl.NumberFormat("en", { maximumFractionDigits: 1 });
const brief = new Intl.NumberFormat("en", { notation: "compact", maximumFractionDigits: 1 });
export const num = (n) => (n < 10000 ? whole : brief).format(n);

export function time(s) {
  if (s < 90) return `${Math.round(s)} seconds`;
  if (s < 5400) return `${Math.round(s / 60)} minutes`;
  if (s < 129600) return `${Math.round(s / 3600)} hours`;
  return `${Math.round(s / 86400)} days`;
}

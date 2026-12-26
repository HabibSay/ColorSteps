// Pont vers le moteur Rust de l'application (site/engine).

let engine;

export async function load(bytes) {
  const { instance } = await WebAssembly.instantiate(bytes, {});
  engine = instance.exports;
}

/** Réponse du moteur, ou `null` si la demande est illisible. */
export function ask(request) {
  const text = new TextEncoder().encode(JSON.stringify(request));
  const input = engine.reserve(text.length);
  new Uint8Array(engine.memory.buffer, input, text.length).set(text);
  const output = engine.ask(input, text.length);
  const length = new DataView(engine.memory.buffer).getUint32(output, true);
  const reply = new TextDecoder().decode(
    new Uint8Array(engine.memory.buffer, output + 4, length),
  );
  engine.release(output, length + 4);
  return length ? JSON.parse(reply) : null;
}

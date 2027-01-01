// Whether a question asks the app to take her somewhere. The team may name a place with any question; the screen
// moves by itself only when she asked for that, in the imperative or as a request addressed to the app.

/** Where a request can start: the beginning, after punctuation, and after the small words that lead into one. */
const START = String.raw`(?:^|[.!?;:,¿¡\n—]|\by\b)\s*(?:(?:por favor|porfa|vale|venga|anda|oye|bueno|ahora|entonces|ok)\b[\s,]*)*`;
/** A request written as a statement: «abre» and «ve a» in a question are about someone in the story. */
const IMPERATIVE_START = String.raw`(?:^|[.!;:\n])\s*(?:(?:por favor|porfa|vale|venga|anda|oye|bueno|ahora|entonces|ok)\b[\s,]*)*`;
/** «a la escaleta», «al faro», «a Nora»: somewhere, not «a ver» or «a revisar». */
const SOMEWHERE = String.raw`(?:al\b|a (?!(?:ver|por|tener|hacer|seguir)\b)(?![a-z]+(?:ar|er|ir)(?:l[aeo]s?|nos|me)?\b)[a-z0-9«"])`;

const ASKS: readonly RegExp[] = [
  // With «me», «nos» or the thing in the verb, it can only be said to the app.
  new RegExp(`${START}(?:abreme|abrenos|abrel[ao]s?|llevame|llevanos|muestramel[ao]s?|ensenamel[ao]s?)\\b`),
  new RegExp(`${START}(?:ensename|muestrame|ensenanos|muestranos)\\b(?! (?:como|a [a-z]+(?:ar|er|ir)\\b|por que))`),
  new RegExp(`${START}dejame ver\\b(?! (?:si|que|como)\\b)`),
  new RegExp(`${START}(?:puedes|podrias) (?:abrir(?:me|nos)?|llevar(?:me|nos)|ensenar(?:me|nos)|mostrar(?:me|nos))\\b(?! (?:como|por que)\\b)`),
  new RegExp(`${START}me (?:puedes|podrias) (?:abrir|llevar|ensenar|mostrar)\\b(?! (?:como|por que)\\b)`),
  new RegExp(`${START}me (?:abres|llevas|ensenas|muestras)\\b(?! (?:como|por que)\\b)`),
  // «Abre el capítulo con una imagen más fuerte» is about how it begins, not about going there.
  new RegExp(`${IMPERATIVE_START}abre\\b(?! (?:bien|mal|asi)\\b)(?![^.!?;:\\n]*\\bcon\\b)`),
  new RegExp(`${IMPERATIVE_START}(?:ve|vete|vamos) ${SOMEWHERE}`),
];

/** Small letters without accents, and without what is quoted: words someone says in the story ask for nothing. */
function plain(question: string): string {
  return question
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replace(/«[^»]*»|“[^”]*”|"[^"]*"/g, ' « ')
    .replace(/[ \t]+/g, ' ');
}

export function asksToGo(question: string): boolean {
  const words = plain(question);
  return ASKS.some((ask) => ask.test(words));
}

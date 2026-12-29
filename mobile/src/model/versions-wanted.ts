// «Ver diferencias» pressed away from the text: the question waits here until the part it is about is on screen.
let wanted: string | null = null;

export function wantVersions(question: string): void {
  wanted = question;
}

/** The question she asked to see, once. */
export function takeWantedVersions(question: string): boolean {
  if (wanted !== question) return false;
  wanted = null;
  return true;
}

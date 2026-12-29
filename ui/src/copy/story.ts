// What the story says about itself: what each character moves, and what it plants and pays.
// Re-exported by `es.ts`: every string is still read as `es.story.<key>`.
import { say } from './words';


export const storyCopy = {
  story: {
    get heading() { return say('{=Persons} y desenlaces'); },
    get functionTitle() { return say('Qué mueve cada {=person}'); },
    setupsTitle: 'Lo que se planta y lo que se cumple',
    get quiet() { return say('{name} aparece en {count} {=units} [=unit:seguidos|seguidas] ({first} a {last}) y no mueve nada.'); },
    get quietFix() { return say('Dale algo que mover en [=unit:un próximo|una próxima] {=unit}, o deja que sea de fondo.'); },
    get stalled() { return say('El arco «{name}» está anunciado y no avanza desde hace {count} {=units}.'); },
    stalledSince: 'Avanzó por última vez en {part}.',
    get stalledNever() { return say('Todavía no ha avanzado en [=unit:ningún|ninguna] {=unit}.'); },
    get stalledFix() { return say('Muévelo en [=unit:el|la] {=unit} que sigue, o ajusta lo que anuncia {place}.'); },
    get paidWithoutSetup() { return say('«{name}» se cumple en {part}, {=scene} {scene}{place}, y nada lo plantó antes.'); },
    get paidWithoutSetupFix() { return say('Plántalo antes: nómbralo en [=scene:un|una] {=scene} anterior.'); },
    get plantedNotPaid() { return say('«{name}» se planta en {part}, {=scene} {scene}{place}, y no ha vuelto.'); },
    plantedNotPaidFix: 'Decide dónde se cumple, o ciérralo o abandónalo en su raíz.',
    atPlace: ' ({place})',
    quote: '«{quote}»',
    openRoot: 'Abrir la raíz',
    get openPart() { return say('Ir [=unit:al|a la] {=unit}'); },
    // The strip of a root card.
    get strip() { return say('Función por {=units}'); },
    stripCell: '{part}: {what}',
    absent: 'no aparece',
    unseen: 'aparece; aún no has mirado qué mueve',
    quietCell: 'aparece y no mueve nada',
    moved: 'mueve {what}',
    movedArc: 'mueve «{arc}»: {what}',
    get arcStrip() { return say('Avance del arco por {=units}'); },
    arcAdvanced: 'avanza',
    arcQuiet: 'no avanza',
    // The Cronología spans.
    spanGap: 'Plantación y desenlace',
  },
} as const;

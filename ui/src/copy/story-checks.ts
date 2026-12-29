// The scenes against the story's time and against who knows what: the warnings of Revisar, the scene
// lanes of Cronología and the names the scene popover suggests. Re-exported by `es.ts`: every string is
// still read as `es.storyChecks.<key>`.
import { say } from './words';


export const storyChecksCopy = {
  storyChecks: {
    heading: 'Cronología y Descubrimientos',
    get group() { return say('Avisos de [=scene:los|las] {=scenes}'); },
    timeBadge: 'Cronología',
    ledgerBadge: 'Descubrimientos',
    get place() { return say('{part} · {=scene} {n}'); },
    get placeWith() { return say('{part} · {=scene} {n} · {place}'); },
    get goTo() { return say('Ir [=scene:al|a la] {=scene}'); },
    fixLabel: 'Qué hacer',
    unknownWhen: 'sin fecha',
    get outOfOrder() { return say('Se cuenta después [=scene:del|de la] {=scene} {other} ({otherWhen}) y ocurre antes ({when}), y no dice que sea un recuerdo.'); },
    get outOfOrderFix() { return say('Corrige la fecha, mueve [=scene:el|la] {=scene} o ponle el tipo «Recuerdo».'); },
    get cueContradicts() { return say('Abre con «{cue}», pero su fecha ({when}) no es posterior a la [=scene:del|de la] {=scene} {other} ({otherWhen}).'); },
    get cueContradictsFix() { return say('Corrige la fecha o cambia cómo abre [=scene:el|la] {=scene}.'); },
    get outsideSpan() { return say('Ocurre fuera de los {days} días que cubre su {=top}{range}.'); },
    outsideSpanRange: ' (del {from} al {to})',
    get outsideSpanFix() { return say('Corrige su fecha, o los días que cubre [=top:el|la] {=top} en el índice de la obra.'); },
    restrictedAlias: '{speaker} dice «{word}», un apodo de {root} que no es suyo.',
    restrictedAliasFix: 'Cambia el apodo en esta línea, o añade a {speaker} a quienes lo usan en la ficha de {root}.',
    get unknownFact() { return say('{speaker} habla de «{word}» antes [=scene:del|de la] {=scene} donde lo sabe ({where}).'); },
    unknownFactFix: 'Mueve o cambia la línea, o corrige desde dónde lo sabe {speaker} en la ficha de {root}.',
    unknownFactNever: '{speaker} habla de «{word}», pero en la ficha de {root} figura que no lo sabe.',
    unknownFactNeverFix: 'Cambia la línea, o quita a {speaker} de quienes no lo saben.',
    get failed() { return say('No se han podido leer los avisos de [=scene:los|las] {=scenes}.'); },
    timeline: {
      get scenes() { return say('{=Scenes}'); },
      get scenesHint() { return say('Dentro de cada {=unit}, con cuándo y dónde ocurren'); },
      get scenesNone() { return say('Aún no hay {=scenes} con cuándo o dónde. Se ponen desde la ventana de cada {=scene}.'); },
      noWhen: 'Sin cuándo',
      get scene() { return say('{=Scene} {n} de {part}'); },
      get sceneLabel() { return say('{=Scene} {n} de {part}: {when}'); },
      warned: 'Tiene un aviso en Revisar',
      get unplaced() { return say('No se puede leer como un momento de [=story:el|la] {=story}'); },
      get legendWarned() { return say('{=Scene} con aviso'); },
      get legendScene() { return say('{=Scene}'); },
    },
    suggest: {
      place: 'Lugares que nombra',
      present: 'Quién aparece',
      use: 'Usar {name}',
      add: 'Añadir {name}',
    },
  },
} as const;

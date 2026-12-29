// Who is present in a scene: the check the author starts, the proposals she decides and the words around them.
// Re-exported by `es.ts`: every string is still read as `es.presence.<key>`.
import { say } from './words';


export const presenceCopy = {
  presence: {
    checkRelation: 'Comprobar con IA',
    checkPart: 'Comprobar quién está',
    get about() { return say('La IA propone quién está presente en cada {=scene}; tú decides cuáles aceptas.'); },
    willRead: 'Leerá {scenes} de {parts}.',
    get scenesOne() { return say('1 {=scene}'); },
    get scenesMany() { return say('{count} {=scenes}'); },
    get partsOne() { return say('1 {=unit}'); },
    get partsMany() { return say('{count} {=units}'); },
    get nothingToRead() { return say('No hay {=scenes} que comprobar ahora.'); },
    start: 'Comprobar',
    notNow: 'Ahora no',
    stop: 'Detener',
    get reading() { return say('La IA está leyendo [=scene:los|las] {=scenes}…'); },
    found: 'La IA ha terminado. Decide qué propuestas aceptas.',
    foundNone: 'La IA no ha encontrado a nadie más.',
    stopped: 'Comprobación detenida. Lo que ya había propuesto sigue aquí.',
    offline: 'Conecta Claude Code o Codex en Ajustes, en Conexiones, para comprobar quién está. Mientras tanto, nada cambia.',
    failed: 'La IA no ha podido terminar la comprobación. Puedes volver a intentarlo.',
    busy: 'Hay otra tarea de la IA en marcha. Vuelve a intentarlo cuando termine.',
    get proposal() { return say('Según la IA, {name} está en [=scene:el|la] {=scene} {number}: “{quote}”'); },
    get partLabel() { return say('{part}, {=scene} {number}'); },
    card: 'Propuesta de la IA',
    accept: 'Aceptar',
    dismiss: 'Descartar',
    get acceptFailed() { return say('No se ha podido guardar. Si [=unit:el|la] {=unit} está [=unit:aprobado|aprobada], [=unit:desbloquéalo|desbloquéala] antes de aceptar; si el texto cambió, vuelve a comprobar.'); },
    dismissFailed: 'No se ha podido descartar. Puedes volver a intentarlo.',
  },
} as const;

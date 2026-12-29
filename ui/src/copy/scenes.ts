// Scenes inside the parts: the divider, the popover with what the author says about a scene, and the navigator's scene rows.
// Re-exported by `es.ts`: every string is still read as `es.scenes.<key>`.
import { say } from './words';


export const scenesCopy = {
  scenes: {
    get scene() { return say('{=Scene} {n}'); },
    get list() { return say('{=Scenes} de {label}'); },
    get expand() { return say('Mostrar [=scene:los|las] {=scenes} de {label}'); },
    get collapse() { return say('Ocultar [=scene:los|las] {=scenes} de {label}'); },
    get rowOpen() { return say('Ir [=scene:al|a la] {=scene} {n}'); },
    get noCursor() { return say('Pon el cursor en un párrafo para empezar [=scene:un|una] {=scene}.'); },
    get tab() { return say('{=Scene} {n}. Datos [=scene:del|de la] {=scene}'); },
    get dialog() { return say('{=Scene} {n}'); },
    when: 'Cuándo',
    get whenHint() { return say('En [=story:el|la] {=story}, con tus palabras'); },
    place: 'Dónde',
    present: 'Quién está',
    presentHint: 'Separa los nombres con comas',
    kind: 'Tipo',
    kindNone: 'Sin tipo',
    get note() { return say('Se guarda en [=scene:el propio|la propia] {=scene}, dentro del archivo [=unit:del|de la] {=unit}.'); },
    save: 'Guardar',
    join: 'Unir con la anterior',
    get remove() { return say('Quitar {=jump}'); },
    get removeAsk() { return say('Quitar el {=jump}'); },
    get removeBody() { return say('[=scene:Los dos|Las dos] {=scenes} tienen datos. Al quitar el {=jump} se juntan y se queda con los datos [=scene:del primero|de la primera]; los [=scene:del segundo|de la segunda] se pierden.'); },
    removeConfirm: 'Quitar y juntar',
    cancel: 'Cancelar',
    close: 'Cerrar',
    get failed() { return say('No se ha podido guardar [=scene:el|la] {=scene}.'); },
    get unsure() { return say('[=unit:El|La] {=unit} ha cambiado desde que escribiste estos datos. Comprueba que son de [=scene:este|esta] {=scene} antes de guardar.'); },
  },
} as const;

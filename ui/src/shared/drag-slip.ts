/** Where the pointer stands on the picture: on the grip, past the room the slip keeps around itself. */
const POINTER = { x: 44, y: 46 };

/** A copy of an icon as it is already drawn: a new `ki-icon` would not have drawn itself yet when the system looks. */
function copyOf(mark: Element): Node {
  return (mark.shadowRoot?.querySelector('svg') ?? mark).cloneNode(true);
}

/**
 * Puts under the pointer the slip EstadosNavegador draws for what is dragged, instead of the whole row: the grip, the
 * icon of a root and the name. The system takes its picture as the drag starts, so the slip stays only for that tick.
 */
export function dragSlip(transfer: DataTransfer, row: Element, slip: { name: string; width: number; marks: readonly (Element | null)[] }): void {
  const held = document.createElement('div');
  held.className = 'vv-drag-slip';
  const card = held.appendChild(document.createElement('span'));
  card.className = 'vv-row vv-dragging';
  card.style.width = `${slip.width}px`;
  card.append(...slip.marks.flatMap((mark) => (mark ? [copyOf(mark)] : [])));
  card.appendChild(document.createElement('span')).textContent = slip.name;
  (row.closest('.vv-window') ?? document.body).append(held);
  transfer.setDragImage(held, POINTER.x, POINTER.y);
  setTimeout(() => held.remove(), 0);
}

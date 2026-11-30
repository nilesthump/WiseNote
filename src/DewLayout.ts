// Untransformed positions along the container's layout axis.
export type DewInterval = { start: number; size: number; movable: boolean };

function freeSpace(
  items: DewInterval[],
  index: number,
  direction: -1 | 1,
  extent: number,
) {
  let cursor =
    direction < 0 ? items[index].start : items[index].start + items[index].size;
  let free = 0;
  for (let i = index + direction; i >= 0 && i < items.length; i += direction) {
    const { start, size, movable } = items[i];
    free += direction < 0 ? cursor - start - size : start - cursor;
    if (!movable) return free;
    cursor = direction < 0 ? start : start + size;
  }
  return free + (direction < 0 ? cursor : extent - cursor);
}

export function expandDew(
  items: DewInterval[],
  index: number,
  extent: number,
  maxScale: number,
  pushRatio = 0,
) {
  const offsets = items.map(() => 0);
  const active = items[index];
  if (!active?.movable || !active.size) return { scale: 1, offsets };
  const roomBefore = freeSpace(items, index, -1, extent);
  const roomAfter = freeSpace(items, index, 1, extent);
  const growth = Math.max(
    0,
    Math.min((active.size * maxScale - active.size) / 2, roomBefore, roomAfter),
  );
  function pushNeighbours(direction: -1 | 1, room: number) {
    let travel = growth;
    for (let i = index + direction; items[i]?.movable; i += direction) {
      const previous = items[i - direction];
      const next = items[i];
      const gap =
        direction < 0
          ? previous.start - next.start - next.size
          : next.start - previous.start - previous.size;
      if (travel <= gap) break;
      // Only the initial contact adds momentum. Subsequent gaps absorb it.
      if (i === index + direction) {
        travel = Math.min(room, travel + active.size * pushRatio);
      }
      travel -= gap;
      offsets[i] = direction * travel;
    }
  }
  pushNeighbours(-1, roomBefore);
  pushNeighbours(1, roomAfter);
  return { scale: 1 + (growth * 2) / active.size, offsets };
}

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
) {
  const offsets = items.map(() => 0);
  const active = items[index];
  if (!active?.movable || !active.size) return { scale: 1, offsets };
  const growth = Math.max(
    0,
    Math.min(
      (active.size * (maxScale - 1)) / 2,
      freeSpace(items, index, -1, extent),
      freeSpace(items, index, 1, extent),
    ),
  );
  let left = active.start - growth;
  for (let i = index - 1; i >= 0 && items[i].movable; i--) {
    offsets[i] = Math.min(0, left - items[i].start - items[i].size);
    left = items[i].start + offsets[i];
  }
  let right = active.start + active.size + growth;
  for (let i = index + 1; i < items.length && items[i].movable; i++) {
    offsets[i] = Math.max(0, right - items[i].start);
    right = items[i].start + items[i].size + offsets[i];
  }
  return { scale: 1 + (growth * 2) / active.size, offsets };
}

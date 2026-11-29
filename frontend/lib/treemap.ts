import { RANKED_PAINTS as colors, CHART_PAINTS } from './chart-colors.ts';

export interface WeightedNode {
  id: number;
  name: string;
  value: number;
  directory: boolean;
  children?: WeightedNode[];
  paint?: { fill: string; ink: string };
  modified?: number | null;
  files?: number;
  allocationKnown?: boolean;
  incomplete?: boolean;
  represented?: number;
  category?: string;
  latestModified?: number | null;
  modifiedKnown?: number;
  modifiedTotal?: number;
  search?: { own: boolean; descendants: number; inherited: boolean };
}
export interface Rect extends WeightedNode {
  share?: number;
  x: number;
  y: number;
  width: number;
  height: number;
}

export function layout(nodes: WeightedNode[], width: number, height: number): Rect[] {
  if (width <= 0 || height <= 0) return [];
  const items = nodes
    .filter((n) => Number.isFinite(n.value) && n.value > 0)
    .sort((a, b) => b.value - a.value);
  const total = items.reduce((sum, n) => sum + n.value, 0);
  if (total === 0) return [];
  const scale = (width * height) / total;
  let area = { x: 0, y: 0, width, height };
  const output: Rect[] = [];
  const worst = (sum: number, smallest: number, largest: number, side: number): number => {
    const sideSquared = side * side;
    const sumSquared = sum * sum;
    return Math.max((sideSquared * largest) / sumSquared, sumSquared / (sideSquared * smallest));
  };
  const place = (row: WeightedNode[], sum: number): void => {
    const vertical = area.width >= area.height;
    const side = vertical ? area.height : area.width;
    const depth = sum / side;
    let offset = 0;
    for (const node of row) {
      const length = (node.value * scale) / depth;
      output.push({
        ...node,
        x: area.x + (vertical ? 0 : offset),
        y: area.y + (vertical ? offset : 0),
        width: vertical ? depth : length,
        height: vertical ? length : depth,
      });
      offset += length;
    }
    area = vertical
      ? { ...area, x: area.x + depth, width: Math.max(0, area.width - depth) }
      : { ...area, y: area.y + depth, height: Math.max(0, area.height - depth) };
  };
  let row: WeightedNode[] = [];
  let rowSum = 0;
  let smallest = 0;
  let largest = 0;
  for (const item of items) {
    const scaled = item.value * scale;
    const side = Math.min(area.width, area.height);
    // With descending weights, the first and last areas are the row extrema.
    if (
      row.length &&
      worst(rowSum + scaled, scaled, largest, side) > worst(rowSum, smallest, largest, side)
    ) {
      place(row, rowSum);
      row = [];
      rowSum = 0;
    }
    if (!row.length) largest = scaled;
    row.push(item);
    rowSum += scaled;
    smallest = scaled;
  }
  if (row.length) place(row, rowSum);
  return output;
}

export function nestedLayout(nodes: WeightedNode[], width: number, height: number): Rect[] {
  const output: Rect[] = [];
  const roots = layout(nodes, width, height);
  const total = roots.reduce((sum, root) => sum + root.value, 0);
  for (const parent of roots) {
    output.push({ ...parent, share: parent.value / total });
    const children =
      parent.children?.filter((item) => Number.isFinite(item.value) && item.value > 0) ?? [];
    const sum = children.reduce((total, item) => total + item.value, 0);
    if (!children.length || sum > parent.value || parent.width < 150 || parent.height < 140)
      continue;
    const remainder = parent.value - sum;
    if (remainder > 0)
      children.push({ id: parent.id, name: 'Other', value: remainder, directory: true });
    for (const child of layout(children, parent.width - 12, parent.height - 58)) {
      output.push({
        ...child,
        paint: parent.paint ?? child.paint,
        x: child.x + parent.x + 6,
        y: child.y + parent.y + 52,
      });
    }
  }
  return output;
}

export function rankColor(rank: number): { fill: string; ink: string } {
  return colors[Math.min(Math.max(0, rank), colors.length - 1)] ?? colors[0];
}
export function mapColor(name: string): { fill: string; ink: string } {
  let hash = 0;
  for (const char of name) hash = (Math.imul(hash, 31) + char.charCodeAt(0)) | 0;
  return colors[(hash >>> 0) % colors.length] ?? CHART_PAINTS.neutral;
}
export function color(name: string): string {
  return mapColor(name).fill;
}

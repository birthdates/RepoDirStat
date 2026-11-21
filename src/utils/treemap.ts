import { FileNode, MetricMode, TreemapRect } from '../types';

interface WeightedNode {
  node: FileNode;
  weight: number;
}

export function computeTreemap(
  rootNode: FileNode,
  width: number,
  height: number,
  mode: MetricMode,
  maxDepth = 3
): TreemapRect[] {
  if (width <= 0 || height <= 0) return [];

  const rects: TreemapRect[] = [];

  function layoutLevel(
    parent: FileNode,
    x: number,
    y: number,
    w: number,
    h: number,
    depth: number
  ) {
    if (depth > maxDepth || !parent.children || parent.children.length === 0) {
      return;
    }

    // Filter children with non-zero weight in this mode
    const childrenWithWeights: WeightedNode[] = parent.children
      .map((child) => ({
        node: child,
        weight: mode === 'loc' ? child.loc : child.size,
      }))
      .filter((item) => item.weight > 0);

    if (childrenWithWeights.length === 0) return;

    // Sort descending by weight
    childrenWithWeights.sort((a, b) => b.weight - a.weight);

    const totalWeight = childrenWithWeights.reduce((acc, curr) => acc + curr.weight, 0);
    if (totalWeight <= 0) return;

    // Squarified treemap slice & dice layout
    const remainingItems = [...childrenWithWeights];
    let curX = x;
    let curY = y;
    let curW = w;
    let curH = h;
    let curTotal = totalWeight;

    while (remainingItems.length > 0 && curW > 0 && curH > 0) {
      const isHorizontal = curW >= curH;
      const length = isHorizontal ? curW : curH;

      // Find the row that minimizes max aspect ratio
      const row: WeightedNode[] = [remainingItems.shift()!];
      let rowWeight = row[0].weight;

      while (remainingItems.length > 0) {
        const next = remainingItems[0];
        const nextRowWeight = rowWeight + next.weight;

        // Current max aspect ratio
        const currentWorst = worstAspectRatio(row, rowWeight, length, curTotal, isHorizontal ? curH : curW);
        const nextWorst = worstAspectRatio([...row, next], nextRowWeight, length, curTotal, isHorizontal ? curH : curW);

        if (nextWorst <= currentWorst) {
          row.push(remainingItems.shift()!);
          rowWeight = nextRowWeight;
        } else {
          break;
        }
      }

      // Lay out this row
      const rowFraction = rowWeight / curTotal;
      const rowThickness = Math.max(1, (isHorizontal ? curH : curW) * rowFraction);

      let itemPos = isHorizontal ? curX : curY;

      for (const item of row) {
        const itemFraction = item.weight / rowWeight;
        const itemLength = Math.max(1, length * itemFraction);

        const rx = isHorizontal ? itemPos : curX;
        const ry = isHorizontal ? curY : itemPos;
        const rw = isHorizontal ? itemLength : rowThickness;
        const rh = isHorizontal ? rowThickness : itemLength;

        // Add to rects if it's a leaf file or leaf folder
        if (!item.node.is_dir || depth === maxDepth || item.node.children.length === 0) {
          rects.push({
            node: item.node,
            x0: rx,
            y0: ry,
            x1: rx + rw,
            y1: ry + rh,
            width: rw,
            height: rh,
          });
        } else {
          // Inner directory: draw padding container and recurse into its children if big enough
          const padding = rw > 40 && rh > 40 ? 3 : 1;
          if (rw > 12 && rh > 12 && depth < maxDepth) {
            layoutLevel(
              item.node,
              rx + padding,
              ry + padding,
              Math.max(1, rw - padding * 2),
              Math.max(1, rh - padding * 2),
              depth + 1
            );
          } else {
            rects.push({
              node: item.node,
              x0: rx,
              y0: ry,
              x1: rx + rw,
              y1: ry + rh,
              width: rw,
              height: rh,
            });
          }
        }

        itemPos += itemLength;
      }

      // Update remaining canvas
      if (isHorizontal) {
        curY += rowThickness;
        curH = Math.max(0, curH - rowThickness);
      } else {
        curX += rowThickness;
        curW = Math.max(0, curW - rowThickness);
      }
      curTotal = Math.max(0, curTotal - rowWeight);
    }
  }

  layoutLevel(rootNode, 0, 0, width, height, 1);
  return rects;
}

function worstAspectRatio(
  row: WeightedNode[],
  rowWeight: number,
  sideLength: number,
  totalWeight: number,
  otherSide: number
): number {
  if (row.length === 0 || rowWeight === 0 || sideLength === 0 || totalWeight === 0) return Infinity;
  const rowThickness = (otherSide * (rowWeight / totalWeight));
  if (rowThickness <= 0) return Infinity;

  let worst = 0;
  for (const item of row) {
    const itemLen = (item.weight / rowWeight) * sideLength;
    if (itemLen <= 0) continue;
    const ar = Math.max(itemLen / rowThickness, rowThickness / itemLen);
    if (ar > worst) worst = ar;
  }
  return worst;
}

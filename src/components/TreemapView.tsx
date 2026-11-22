import React, { useState, useEffect, useRef, useMemo } from 'react';
import { FileNode, MetricMode, TreemapRect, ColorMode } from '../types';
import { computeTreemap } from '../utils/treemap';
import { formatBytes, formatNumber, formatRelativeTime, getChurnColor, getAgeColor } from '../utils/formatters';
import { ChevronRight, Home, ZoomIn, Maximize2, Flame, Clock } from 'lucide-react';

interface TreemapViewProps {
  root: FileNode;
  selectedNode: FileNode | null;
  onSelectNode: (node: FileNode) => void;
  metricMode: MetricMode;
  totalLoc: number;
  colorMode?: ColorMode;
}

export const TreemapView: React.FC<TreemapViewProps> = ({
  root,
  selectedNode,
  onSelectNode,
  metricMode,
  totalLoc,
  colorMode = 'language',
}) => {
  const containerRef = useRef<HTMLDivElement>(null);
  const [dimensions, setDimensions] = useState({ width: 600, height: 400 });
  const [hoveredRect, setHoveredRect] = useState<TreemapRect | null>(null);
  const [zoomNode, setZoomNode] = useState<FileNode>(root);

  // Helper to find the parent folder of a given file path
  function findParentFolder(current: FileNode, targetPath: string): FileNode | null {
    if (!targetPath || current.path === targetPath) return current;
    for (const child of current.children) {
      if (child.path === targetPath) {
        return current;
      }
      if (child.is_dir && (targetPath.startsWith(child.path + '/') || child.path === '')) {
        const found = findParentFolder(child, targetPath);
        if (found) return found;
      }
    }
    return null;
  }

  // Synchronize middle visualization with highlighted folder/file
  useEffect(() => {
    if (!selectedNode || !selectedNode.path) {
      setZoomNode(root);
      return;
    }

    if (selectedNode.is_dir) {
      // Whenever a folder is highlighted, change the middle visualization to that folder's contents!
      setZoomNode(selectedNode);
    } else {
      // For files: ensure the file's parent folder is displayed in the treemap
      const isInsideCurrentZoom =
        zoomNode.path === '' ||
        selectedNode.path.startsWith(zoomNode.path + '/');

      if (!isInsideCurrentZoom) {
        const parent = findParentFolder(root, selectedNode.path);
        setZoomNode(parent || root);
      }
    }
  }, [selectedNode, root]);

  // Resize observer
  useEffect(() => {
    if (!containerRef.current) return;
    const observer = new ResizeObserver((entries) => {
      for (const entry of entries) {
        const { width, height } = entry.contentRect;
        if (width > 0 && height > 0) {
          setDimensions({ width, height });
        }
      }
    });
    observer.observe(containerRef.current);
    return () => observer.disconnect();
  }, []);

  // Compute squarified layout based on zoomNode and current metricMode
  const rects = useMemo(() => {
    return computeTreemap(
      zoomNode,
      dimensions.width,
      dimensions.height,
      metricMode,
      3
    );
  }, [zoomNode, dimensions, metricMode]);

  // Max commits in visible tiles to scale the churn heatmap dynamically
  const maxTileCommits = useMemo(() => {
    return rects.reduce((max, r) => Math.max(max, r.node.commit_count || 0), 10);
  }, [rects]);

  // Resolves block color based on active colorMode
  const getNodeColor = (node: FileNode): string => {
    if (colorMode === 'churn') {
      return getChurnColor(node.commit_count || 0, maxTileCommits);
    }
    if (colorMode === 'age') {
      return getAgeColor(node.last_modified_ts);
    }
    return node.color || '#444c56';
  };

  // Breadcrumb path from root to zoomNode
  const breadcrumbs = useMemo(() => {
    const list: FileNode[] = [];
    if (!zoomNode.path) return [root];

    function findPath(current: FileNode, targetPath: string): boolean {
      list.push(current);
      if (current.path === targetPath) return true;
      for (const child of current.children) {
        if (findPath(child, targetPath)) return true;
      }
      list.pop();
      return false;
    }

    findPath(root, zoomNode.path);
    return list.length > 0 ? list : [root];
  }, [root, zoomNode]);

  return (
    <div className="flex-1 flex flex-col bg-[#141416] overflow-hidden relative">
      {/* Top Bar: Breadcrumb Navigation & Zoom Actions */}
      <div className="h-9 bg-[#1c1c1f] border-b border-[#2d2d31] flex items-center justify-between px-3 text-xs select-none z-10 shrink-0">
        {/* Breadcrumb Trail */}
        <div className="flex items-center space-x-1.5 overflow-x-auto text-[#a1a1aa] font-mono text-[11px] py-1">
          <button
            onClick={() => onSelectNode(root)}
            className="flex items-center hover:text-white transition-colors"
            title="Root"
          >
            <Home className="w-3.5 h-3.5 mr-1 text-[#0a84ff]" />
            <span>{root.name || 'root'}</span>
          </button>

          {breadcrumbs.slice(1).map((crumb, idx) => (
            <React.Fragment key={crumb.path || idx}>
              <ChevronRight className="w-3 h-3 text-[#52525b] shrink-0" />
              <button
                onClick={() => onSelectNode(crumb)}
                className={`hover:text-white transition-colors truncate max-w-[140px] ${
                  idx === breadcrumbs.length - 2 ? 'text-white font-medium' : ''
                }`}
                title={crumb.path}
              >
                {crumb.name}
              </button>
            </React.Fragment>
          ))}
        </div>

        {/* Action icons */}
        <div className="flex items-center space-x-2 text-[#71717a]">
          <span className="text-[11px] text-[#8e8e93]">
            {rects.length} blocks • Sized by {metricMode === 'loc' ? 'LOC' : 'File Size'}
          </span>
          {zoomNode.path && (
            <button
              onClick={() => onSelectNode(root)}
              className="p-1 hover:text-white rounded bg-[#27272a] hover:bg-[#34343a] text-xs transition-colors flex items-center space-x-1 px-1.5"
              title="Reset Zoom to Root (⌘0)"
            >
              <Maximize2 className="w-3 h-3 text-[#0a84ff]" />
              <span className="text-[10px] text-[#a1a1aa]">Root</span>
            </button>
          )}
        </div>
      </div>

      {/* Main Treemap Canvas Container */}
      <div
        ref={containerRef}
        className="flex-1 relative overflow-hidden bg-[#111113] select-none"
        onMouseLeave={() => setHoveredRect(null)}
      >
        {rects.length === 0 ? (
          <div className="absolute inset-0 flex flex-col items-center justify-center text-[#71717a] space-y-2">
            <ZoomIn className="w-8 h-8 text-[#3f3f46]" />
            <p className="text-xs">No elements with {metricMode === 'loc' ? 'lines of code' : 'size'} found in this folder.</p>
          </div>
        ) : (
          rects.map((r, i) => {
            const isSelected = selectedNode?.path === r.node.path;
            const isHovered = hoveredRect?.node.path === r.node.path;
            const showLabel = r.width > 48 && r.height > 24;
            const showSub = r.width > 70 && r.height > 42;

            // Block color: use dynamic node color based on colorMode
            const blockColor = getNodeColor(r.node);

            // Subtag text for larger tiles based on colorMode
            const subtag =
              colorMode === 'churn'
                ? `${r.node.commit_count || 0} commits`
                : colorMode === 'age'
                ? formatRelativeTime(r.node.last_modified_ts)
                : r.node.language;

            return (
              <div
                key={r.node.path || i}
                onClick={() => onSelectNode(r.node)}
                onDoubleClick={() => {
                  if (r.node.is_dir && r.node.children.length > 0) {
                    setZoomNode(r.node);
                  }
                }}
                onMouseEnter={() => setHoveredRect(r)}
                className={`absolute cursor-pointer transition-all duration-75 overflow-hidden flex flex-col justify-between p-1 rounded-sm border ${
                  isSelected
                    ? 'ring-2 ring-white z-20 shadow-lg border-white'
                    : isHovered
                    ? 'brightness-125 z-10 border-white/60'
                    : 'border-black/50 hover:border-white/40'
                }`}
                style={{
                  left: `${r.x0}px`,
                  top: `${r.y0}px`,
                  width: `${Math.max(2, r.width - 1)}px`,
                  height: `${Math.max(2, r.height - 1)}px`,
                  backgroundColor: blockColor,
                  // Cushion-like subtle lighting effect inspired by WinDirStat / MacDirStat
                  backgroundImage:
                    'radial-gradient(circle at 35% 25%, rgba(255,255,255,0.22) 0%, rgba(0,0,0,0.35) 100%)',
                }}
                title={`${r.node.path} (${formatNumber(r.node.loc)} LOC, ${formatBytes(r.node.size)})`}
              >
                {showLabel && (
                  <div className="pointer-events-none drop-shadow-[0_1px_2px_rgba(0,0,0,0.9)]">
                    <div className="text-[10px] font-mono font-medium text-white truncate leading-tight">
                      {r.node.name}
                    </div>
                    {showSub && (
                      <div className="text-[9px] font-mono text-white/80 truncate leading-tight">
                        {metricMode === 'loc'
                          ? `${formatNumber(r.node.loc)} LOC`
                          : formatBytes(r.node.size)}
                      </div>
                    )}
                  </div>
                )}

                {/* Subtag for large tiles */}
                {r.width > 85 && r.height > 55 && subtag && (
                  <div className="text-[8px] font-mono uppercase tracking-wider text-white/80 bg-black/50 px-1 py-0.5 rounded self-start mt-auto pointer-events-none">
                    {subtag}
                  </div>
                )}
              </div>
            );
          })
        )}

        {/* Hover Floating Tooltip */}
        {hoveredRect && (
          <div
            className="absolute z-30 pointer-events-none bg-[#1e1e24] text-white p-2.5 rounded-lg border border-[#3e3e48] shadow-2xl text-xs max-w-xs transition-opacity"
            style={{
              left: Math.min(
                dimensions.width - 240,
                Math.max(10, hoveredRect.x0 + hoveredRect.width / 2 - 100)
              ),
              top: Math.max(10, hoveredRect.y0 - 75),
            }}
          >
            <div className="font-semibold text-white truncate text-[11px] font-mono flex items-center space-x-1.5">
              <span
                className="w-2.5 h-2.5 rounded-full inline-block shrink-0"
                style={{ backgroundColor: getNodeColor(hoveredRect.node) }}
              />
              <span>{hoveredRect.node.name}</span>
            </div>
            <div className="text-[10px] text-[#9ca3af] truncate mt-0.5">
              {hoveredRect.node.path || '/'}
            </div>
            <div className="grid grid-cols-2 gap-2 mt-1.5 pt-1.5 border-t border-[#2e2e38] text-[11px] font-mono">
              <div>
                <span className="text-[#8e8e93]">LOC: </span>
                <span className="text-[#0a84ff] font-semibold">
                  {formatNumber(hoveredRect.node.loc)}
                </span>
                <span className="text-[9px] text-[#71717a] ml-1">
                  ({totalLoc > 0 ? ((hoveredRect.node.loc / totalLoc) * 100).toFixed(1) : 0}%)
                </span>
              </div>
              <div>
                <span className="text-[#8e8e93]">Size: </span>
                <span className="text-[#30d158] font-semibold">
                  {formatBytes(hoveredRect.node.size)}
                </span>
              </div>
              {colorMode === 'churn' && (
                <div className="col-span-2 text-[#f0883e]">
                  <span className="text-[#8e8e93]">Git Churn: </span>
                  <span className="font-semibold">{hoveredRect.node.commit_count || 0} commits</span>
                </div>
              )}
              {colorMode === 'age' && (
                <div className="col-span-2 text-[#388bfd]">
                  <span className="text-[#8e8e93]">Last Touched: </span>
                  <span className="font-semibold">{formatRelativeTime(hoveredRect.node.last_modified_ts)}</span>
                </div>
              )}
            </div>
          </div>
        )}
      </div>

      {/* Slim Heatmap Legend Bar when in Git Churn or Age mode */}
      {colorMode !== 'language' && (
        <div className="h-6 bg-[#161619] border-t border-[#2d2d31] flex items-center justify-between px-3 text-[10px] text-[#8e8e93] font-mono select-none z-10 shrink-0">
          {colorMode === 'churn' ? (
            <>
              <div className="flex items-center space-x-1.5">
                <Flame className="w-3 h-3 text-[#f0883e]" />
                <span className="text-white font-medium">Git Churn:</span>
                <span>Low (Quiet)</span>
              </div>
              <div className="w-36 h-2 rounded-full mx-2" style={{ background: 'linear-gradient(to right, #1b2a4a, #23416d, #d29922, #f0883e, #da3633)' }} />
              <div className="flex items-center space-x-1.5">
                <span>Hotspot (High Churn)</span>
              </div>
            </>
          ) : (
            <>
              <div className="flex items-center space-x-1.5">
                <Clock className="w-3 h-3 text-[#2ea043]" />
                <span className="text-white font-medium">Code Freshness:</span>
                <span>Fresh (&lt;30d)</span>
              </div>
              <div className="w-36 h-2 rounded-full mx-2" style={{ background: 'linear-gradient(to right, #2ea043, #388bfd, #d29922, #484f58)' }} />
              <div className="flex items-center space-x-1.5">
                <span>Legacy (&gt;1y)</span>
              </div>
            </>
          )}
        </div>
      )}
    </div>
  );
};

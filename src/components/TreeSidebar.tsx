import React, { useState } from 'react';
import {
  ChevronRight,
  ChevronDown,
  Folder,
  FolderOpen,
  FileCode,
  FileText,
  FileImage,
  File,
  ChevronsUpDown,
} from 'lucide-react';
import { FileNode, MetricMode, SortField } from '../types';
import { formatBytes, formatNumber } from '../utils/formatters';

interface TreeSidebarProps {
  root: FileNode;
  selectedNode: FileNode | null;
  onSelectNode: (node: FileNode) => void;
  metricMode: MetricMode;
  sortField: SortField;
  totalLoc: number;
  totalSize: number;
  searchQuery: string;
}

export const TreeSidebar: React.FC<TreeSidebarProps> = ({
  root,
  selectedNode,
  onSelectNode,
  metricMode,
  sortField,
  totalLoc,
  totalSize,
  searchQuery,
}) => {
  const [expandedPaths, setExpandedPaths] = useState<Set<string>>(
    new Set(['', 'src', 'arch', 'drivers', 'tools'])
  );

  const toggleExpand = (path: string, e: React.MouseEvent) => {
    e.stopPropagation();
    setExpandedPaths((prev) => {
      const next = new Set(prev);
      if (next.has(path)) {
        next.delete(path);
      } else {
        next.add(path);
      }
      return next;
    });
  };

  const expandAll = () => {
    const all = new Set<string>();
    function collect(node: FileNode) {
      if (node.is_dir) {
        all.add(node.path);
        node.children.forEach(collect);
      }
    }
    collect(root);
    setExpandedPaths(all);
  };

  const collapseAll = () => {
    setExpandedPaths(new Set(['']));
  };

  const getFileIcon = (node: FileNode, isExpanded: boolean) => {
    if (node.is_dir) {
      return isExpanded ? (
        <FolderOpen className="w-3.5 h-3.5 text-[#e5a00d] shrink-0" />
      ) : (
        <Folder className="w-3.5 h-3.5 text-[#e5a00d] shrink-0" />
      );
    }
    switch (node.category) {
      case 'Code':
        return <FileCode className="w-3.5 h-3.5 shrink-0" style={{ color: node.color }} />;
      case 'Docs':
        return <FileText className="w-3.5 h-3.5 text-[#3fb950] shrink-0" />;
      case 'Assets':
        return <FileImage className="w-3.5 h-3.5 text-[#bc8cff] shrink-0" />;
      default:
        return <File className="w-3.5 h-3.5 text-[#8b949e] shrink-0" />;
    }
  };

  // Sort node children based on sortField
  const sortChildren = (children: FileNode[]): FileNode[] => {
    return [...children].sort((a, b) => {
      // Directories first, then files
      if (a.is_dir !== b.is_dir) {
        return a.is_dir ? -1 : 1;
      }
      if (sortField === 'loc') {
        return b.loc - a.loc;
      } else if (sortField === 'size') {
        return b.size - a.size;
      } else {
        return a.name.localeCompare(b.name);
      }
    });
  };

  const renderNode = (node: FileNode, depth = 0): React.ReactNode => {
    const isExpanded = expandedPaths.has(node.path);
    const isSelected = selectedNode?.path === node.path;
    const hasChildren = node.children && node.children.length > 0;

    // Filter match check
    const matchesSearch =
      !searchQuery ||
      node.name.toLowerCase().includes(searchQuery.toLowerCase()) ||
      node.path.toLowerCase().includes(searchQuery.toLowerCase());

    const hasMatchingDescendant = (n: FileNode): boolean => {
      if (n.name.toLowerCase().includes(searchQuery.toLowerCase())) return true;
      return n.children.some(hasMatchingDescendant);
    };

    if (searchQuery && !matchesSearch && !hasMatchingDescendant(node)) {
      return null;
    }

    const percentage =
      metricMode === 'loc'
        ? totalLoc > 0 ? (node.loc / totalLoc) * 100 : 0
        : totalSize > 0 ? (node.size / totalSize) * 100 : 0;

    return (
      <div key={node.path || 'root'} className="select-none text-xs">
        <div
          onClick={() => onSelectNode(node)}
          className={`flex items-center h-7 px-2 cursor-pointer transition-colors group ${
            isSelected
              ? 'bg-[#0a84ff] text-white font-medium'
              : 'hover:bg-[#232328] text-[#e4e4e7]'
          }`}
          style={{ paddingLeft: `${Math.max(8, depth * 14 + 6)}px` }}
        >
          {/* Chevron */}
          <div
            onClick={(e) => hasChildren && toggleExpand(node.path, e)}
            className="w-4 h-4 flex items-center justify-center shrink-0 mr-1"
          >
            {hasChildren ? (
              isExpanded ? (
                <ChevronDown className="w-3.5 h-3.5 text-[#a1a1aa] group-hover:text-white" />
              ) : (
                <ChevronRight className="w-3.5 h-3.5 text-[#a1a1aa] group-hover:text-white" />
              )
            ) : (
              <span className="w-3.5" />
            )}
          </div>

          {/* Icon */}
          <span className="mr-1.5">{getFileIcon(node, isExpanded)}</span>

          {/* Name */}
          <span className="truncate flex-1 font-mono text-[11px]" title={node.name}>
            {node.name || 'root'}
          </span>

          {/* LOC Value */}
          <span
            className={`w-16 text-right font-mono text-[11px] truncate shrink-0 px-1 ${
              isSelected ? 'text-white' : 'text-[#a1a1aa]'
            }`}
            title={`${formatNumber(node.loc)} Lines of Code`}
          >
            {node.loc > 0 ? formatNumber(node.loc) : '—'}
          </span>

          {/* Size Value */}
          <span
            className={`w-16 text-right font-mono text-[11px] truncate shrink-0 px-1 ${
              isSelected ? 'text-white' : 'text-[#85858b]'
            }`}
            title={`${formatBytes(node.size)}`}
          >
            {formatBytes(node.size)}
          </span>

          {/* Proportion Bar */}
          <div className="w-12 ml-2 shrink-0 flex items-center">
            <div className="w-full bg-[#333338] h-1.5 rounded-full overflow-hidden">
              <div
                className={`h-full rounded-full transition-all ${
                  isSelected ? 'bg-white' : 'bg-[#0a84ff]'
                }`}
                style={{ width: `${Math.min(100, Math.max(2, percentage))}%` }}
              />
            </div>
          </div>
        </div>

        {/* Children */}
        {hasChildren && isExpanded && (
          <div>{sortChildren(node.children).map((child) => renderNode(child, depth + 1))}</div>
        )}
      </div>
    );
  };

  return (
    <aside className="w-96 flex flex-col bg-[#18181b] border-r border-[#2d2d31] select-none shrink-0 overflow-hidden">
      {/* Table Header */}
      <div className="h-8 bg-[#202024] border-b border-[#2d2d31] flex items-center px-2 text-[11px] font-semibold text-[#8e8e93] shrink-0">
        <span className="flex-1 pl-6">Name</span>
        <span className="w-16 text-right px-1">LOC</span>
        <span className="w-16 text-right px-1">Size</span>
        <div className="w-12 ml-2 flex items-center justify-end">
          <button
            onClick={expandedPaths.size > 2 ? collapseAll : expandAll}
            className="p-1 hover:text-white rounded transition-colors"
            title="Expand/Collapse All"
          >
            <ChevronsUpDown className="w-3 h-3" />
          </button>
        </div>
      </div>

      {/* Tree Content */}
      <div className="flex-1 overflow-y-auto overflow-x-hidden py-1">
        {renderNode(root, 0)}
      </div>

      {/* Footer Summary */}
      <div className="h-7 bg-[#1c1c1f] border-t border-[#2d2d31] flex items-center justify-between px-3 text-[10px] text-[#8e8e93] shrink-0 font-mono">
        <span>Files: {formatNumber(root.files_count)}</span>
        <span>Dirs: {formatNumber(root.dirs_count)}</span>
        <span>{formatBytes(root.size)}</span>
      </div>
    </aside>
  );
};

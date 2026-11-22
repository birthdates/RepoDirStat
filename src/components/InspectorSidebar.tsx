import React, { useState } from 'react';
import {
  FileNode,
  LanguageStat,
  CategoryStat,
} from '../types';
import { formatBytes, formatNumber, formatPercent, formatRelativeTime } from '../utils/formatters';
import {
  FileCode,
  Folder,
  Copy,
  ExternalLink,
  Check,
  Code2,
  HardDrive,
  Layers,
  PieChart,
  Flame,
  Clock,
} from 'lucide-react';
import { revealInFileManager } from '../services/tauri';

interface InspectorSidebarProps {
  selectedNode: FileNode | null;
  languages: LanguageStat[];
  categories: CategoryStat[];
  totalLoc: number;
  totalSize: number;
  repoPath?: string;
  isSample?: boolean;
}

export const InspectorSidebar: React.FC<InspectorSidebarProps> = ({
  selectedNode,
  languages,
  categories,
  totalLoc,
  totalSize,
  repoPath = '',
  isSample = false,
}) => {
  const [copied, setCopied] = useState(false);

  // Resolves the full absolute filesystem path for the selected node
  const getResolvedPath = (): string => {
    if (!selectedNode) return repoPath || '';
    if (!selectedNode.path) return repoPath || '';
    if (!repoPath) return selectedNode.path;
    const cleanRepo = repoPath.replace(/\/+$/, '');
    const cleanNode = selectedNode.path.replace(/^\/+/, '');
    return `${cleanRepo}/${cleanNode}`;
  };

  const handleCopyPath = () => {
    const fullPath = getResolvedPath();
    if (fullPath) {
      navigator.clipboard.writeText(fullPath);
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    }
  };

  const handleReveal = () => {
    const fullPath = getResolvedPath();
    if (fullPath) {
      revealInFileManager(fullPath);
    }
  };

  return (
    <aside className="w-80 bg-[#19191c] border-l border-[#2d2d31] flex flex-col select-none overflow-y-auto shrink-0 text-xs">
      {/* SECTION 1: Selected File / Folder Details (MacDirStat Inspector style) */}
      <div className="p-4 border-b border-[#2d2d31] bg-[#1e1e22]/50">
        <div className="flex items-start space-x-3">
          <div className="w-9 h-9 rounded-lg bg-[#27272c] border border-[#37373f] flex items-center justify-center shrink-0">
            {selectedNode?.is_dir ? (
              <Folder className="w-5 h-5 text-[#e5a00d]" />
            ) : (
              <FileCode
                className="w-5 h-5"
                style={{ color: selectedNode?.color || '#58a6ff' }}
              />
            )}
          </div>
          <div className="min-w-0 flex-1">
            <h3 className="font-semibold text-white truncate text-sm" title={selectedNode?.name}>
              {selectedNode ? selectedNode.name || 'Root Repository' : 'Repository Root'}
            </h3>
            <p className="text-[11px] text-[#8e8e93] font-mono truncate" title={selectedNode?.path}>
              {selectedNode?.path ? `/${selectedNode.path}` : '/'}
            </p>
          </div>
        </div>

        {/* Metrics Grid */}
        <div className="grid grid-cols-2 gap-2 mt-3 pt-3 border-t border-[#2d2d31]">
          <div className="bg-[#141416] p-2 rounded border border-[#27272c]">
            <div className="text-[10px] text-[#8e8e93] uppercase tracking-wider flex items-center space-x-1">
              <Code2 className="w-3 h-3 text-[#0a84ff]" />
              <span>Lines of Code</span>
            </div>
            <div className="text-sm font-semibold text-white font-mono mt-0.5">
              {formatNumber(selectedNode ? selectedNode.loc : totalLoc)}
            </div>
            <div className="text-[10px] text-[#71717a]">
              {totalLoc > 0
                ? formatPercent(
                    ((selectedNode ? selectedNode.loc : totalLoc) / totalLoc) * 100
                  )
                : '0%'}{' '}
              of repo
            </div>
          </div>

          <div className="bg-[#141416] p-2 rounded border border-[#27272c]">
            <div className="text-[10px] text-[#8e8e93] uppercase tracking-wider flex items-center space-x-1">
              <HardDrive className="w-3 h-3 text-[#30d158]" />
              <span>File Size</span>
            </div>
            <div className="text-sm font-semibold text-white font-mono mt-0.5">
              {formatBytes(selectedNode ? selectedNode.size : totalSize)}
            </div>
            <div className="text-[10px] text-[#71717a]">
              {totalSize > 0
                ? formatPercent(
                    ((selectedNode ? selectedNode.size : totalSize) / totalSize) * 100
                  )
                : '0%'}{' '}
              of total
            </div>
          </div>
        </div>

        {/* Directory details if folder */}
        {selectedNode?.is_dir && (
          <div className="flex items-center justify-between text-[11px] text-[#8e8e93] mt-2 px-1">
            <span>Files: <strong className="text-white font-mono">{formatNumber(selectedNode.files_count)}</strong></span>
            <span>Directories: <strong className="text-white font-mono">{formatNumber(selectedNode.dirs_count)}</strong></span>
          </div>
        )}

        {/* Git Insights Row */}
        <div className="flex items-center justify-between text-[11px] text-[#8e8e93] mt-2 px-1 pt-2 border-t border-[#26262b] font-mono">
          <span className="flex items-center space-x-1" title="Commits touching this item in the recent git log window">
            <Flame className="w-3 h-3 text-[#f0883e]" />
            <span>Commits: <strong className="text-white font-mono">{formatNumber(selectedNode?.commit_count ?? 0)}</strong></span>
          </span>
          <span className="flex items-center space-x-1" title="Most recent commit timestamp">
            <Clock className="w-3 h-3 text-[#388bfd]" />
            <span>Touched: <strong className="text-white font-mono">{formatRelativeTime(selectedNode?.last_modified_ts)}</strong></span>
          </span>
        </div>

        {/* Action Buttons */}
        <div className="flex items-center space-x-2 mt-3">
          <button
            onClick={handleCopyPath}
            className="flex-1 flex items-center justify-center space-x-1.5 py-1.5 rounded-md bg-[#25252b] hover:bg-[#32323a] text-[#e4e4e7] border border-[#393943] transition-colors"
          >
            {copied ? (
              <Check className="w-3.5 h-3.5 text-[#30d158]" />
            ) : (
              <Copy className="w-3.5 h-3.5 text-[#8e8e93]" />
            )}
            <span className="text-xs">{copied ? 'Copied' : 'Copy Path'}</span>
          </button>

          <button
            onClick={handleReveal}
            disabled={isSample}
            className={`flex-1 flex items-center justify-center space-x-1.5 py-1.5 rounded-md border transition-colors ${
              isSample
                ? 'bg-[#1b1b1f] text-[#636366] border-[#2c2c32] cursor-not-allowed opacity-50'
                : 'bg-[#25252b] hover:bg-[#32323a] text-[#e4e4e7] border-[#393943]'
            }`}
            title={
              isSample
                ? 'Reveal is disabled for the demo sample project. Open a real repository to reveal files.'
                : 'Reveal in Finder / File Manager'
            }
          >
            <ExternalLink className={`w-3.5 h-3.5 ${isSample ? 'text-[#52525b]' : 'text-[#8e8e93]'}`} />
            <span className="text-xs">Reveal</span>
          </button>
        </div>
      </div>

      {/* SECTION 2: Languages Breakdown (GitHub Style - Image 3) */}
      <div className="p-4 border-b border-[#2d2d31]">
        <div className="flex items-center justify-between mb-2">
          <div className="flex items-center space-x-1.5">
            <PieChart className="w-4 h-4 text-[#0a84ff]" />
            <h4 className="font-semibold text-white text-xs">Languages</h4>
          </div>
          <span className="text-[10px] text-[#8e8e93] font-mono">
            {formatNumber(totalLoc)} Total LOC
          </span>
        </div>

        {/* GitHub-style Multi-color Stacked Progress Bar */}
        <div className="w-full h-2 rounded-full overflow-hidden flex bg-[#28282e] mb-3 shadow-inner">
          {languages.map((lang) => (
            <div
              key={lang.name}
              className="h-full transition-all duration-300 hover:opacity-80"
              style={{
                width: `${Math.max(0.5, lang.loc_percentage)}%`,
                backgroundColor: lang.color,
              }}
              title={`${lang.name}: ${formatPercent(lang.loc_percentage)} (${formatNumber(
                lang.loc
              )} LOC)`}
            />
          ))}
        </div>

        {/* Language Details List */}
        <div className="space-y-2 max-h-56 overflow-y-auto pr-1">
          {languages.map((lang) => (
            <div
              key={lang.name}
              className="p-1.5 rounded-md bg-[#131315]/60 hover:bg-[#202026] border border-transparent hover:border-[#2f2f38] transition-colors"
            >
              {/* Row 1: Language Name + Percentage */}
              <div className="flex items-center justify-between text-xs">
                <div className="flex items-center space-x-2">
                  <span
                    className="w-2.5 h-2.5 rounded-full shrink-0"
                    style={{ backgroundColor: lang.color }}
                  />
                  <span className="font-medium text-[#f4f4f5]">{lang.name}</span>
                </div>
                <span className="font-mono font-semibold text-white">
                  {formatPercent(lang.loc_percentage)}
                </span>
              </div>

              {/* Row 2: Formatted comma LOC next to total LOC */}
              <div className="flex items-center justify-between text-[11px] font-mono text-[#8e8e93] mt-1 pl-4.5">
                <span>
                  <strong className="text-[#0a84ff]">{formatNumber(lang.loc)}</strong> / {formatNumber(totalLoc)} LOC
                </span>
                <span className="text-[10px] text-[#71717a]">
                  {formatNumber(lang.files_count)} {lang.files_count === 1 ? 'file' : 'files'}
                </span>
              </div>

              {/* Row 3: Total file size contributed by language */}
              <div className="flex items-center justify-between text-[10px] font-mono text-[#71717a] mt-0.5 pl-4.5">
                <span>
                  Size: <strong className="text-[#30d158]">{formatBytes(lang.size)}</strong> / {formatBytes(totalSize)}
                </span>
                <span>{formatPercent(lang.size_percentage)}</span>
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* SECTION 3: Category Breakdown (MacDirStat Style - Image 2) */}
      <div className="p-4">
        <div className="flex items-center justify-between mb-2">
          <div className="flex items-center space-x-1.5">
            <Layers className="w-4 h-4 text-[#30d158]" />
            <h4 className="font-semibold text-white text-xs">Category Breakdown</h4>
          </div>
          <span className="text-[10px] text-[#8e8e93] font-mono">
            {formatBytes(totalSize)} Total
          </span>
        </div>

        {/* Multi-segment Category Bar */}
        <div className="w-full h-2 rounded-full overflow-hidden flex bg-[#28282e] mb-3">
          {categories.map((cat) => (
            <div
              key={cat.name}
              className="h-full transition-all duration-300"
              style={{
                width: `${Math.max(0.5, cat.size_percentage)}%`,
                backgroundColor: cat.color,
              }}
              title={`${cat.name}: ${formatPercent(cat.size_percentage)} (${formatBytes(
                cat.size
              )})`}
            />
          ))}
        </div>

        {/* Categories List */}
        <div className="space-y-1.5">
          {categories.map((cat) => (
            <div
              key={cat.name}
              className="flex items-center justify-between p-1 rounded hover:bg-[#202026] text-xs transition-colors"
            >
              <div className="flex items-center space-x-2">
                <span
                  className="w-2 h-2 rounded-full shrink-0"
                  style={{ backgroundColor: cat.color }}
                />
                <span className="text-[#e4e4e7]">{cat.name}</span>
              </div>
              <div className="flex items-center space-x-2 text-[11px] font-mono">
                <span className="text-[#a1a1aa]">{formatBytes(cat.size)}</span>
                <span className="text-[#71717a] w-10 text-right">
                  {formatPercent(cat.size_percentage)}
                </span>
              </div>
            </div>
          ))}
        </div>
      </div>
    </aside>
  );
};

import React from 'react';
import { RefreshCw, FolderOpen, Search, ArrowUpDown, Code2, HardDrive, Palette } from 'lucide-react';
import { MetricMode, SortField, ColorMode } from '../types';

interface HeaderProps {
  repoName: string;
  repoPath: string;
  metricMode: MetricMode;
  onMetricModeChange: (mode: MetricMode) => void;
  colorMode: ColorMode;
  onColorModeChange: (mode: ColorMode) => void;
  sortField: SortField;
  onSortFieldChange: (field: SortField) => void;
  searchQuery: string;
  onSearchChange: (query: string) => void;
  onOpenFolder: () => void;
  onRescan: () => void;
  isScanning: boolean;
  isSample?: boolean;
}

export const Header: React.FC<HeaderProps> = ({
  repoName,
  repoPath,
  metricMode,
  onMetricModeChange,
  colorMode,
  onColorModeChange,
  sortField,
  onSortFieldChange,
  searchQuery,
  onSearchChange,
  onOpenFolder,
  onRescan,
  isScanning,
  isSample = false,
}) => {
  return (
    <header className="h-14 bg-[#1b1b1e] border-b border-[#2d2d31] flex items-center justify-between px-4 select-none z-20 shrink-0">
      {/* Left: Branding & Repo Info */}
      <div className="flex items-center space-x-3 min-w-0">
        <div className="flex items-center space-x-2.5">
          <img
            src="/logo.svg"
            alt="RepoDirStat Logo"
            className="w-8 h-8 rounded-lg shadow-md shrink-0 hover:scale-105 transition-transform"
          />
          <div>
            <div className="flex items-center space-x-2">
              <span className="font-semibold text-sm tracking-tight text-white">RepoDirStat</span>
              <span className="text-[10px] font-mono uppercase bg-[#2e2e34] text-[#a1a1aa] px-1.5 py-0.5 rounded border border-[#3f3f46]">
                Git
              </span>
              {isSample && (
                <span className="text-[10px] font-mono uppercase bg-[#3b2a1a] text-[#f59e0b] px-1.5 py-0.5 rounded border border-[#78350f]">
                  Demo
                </span>
              )}
            </div>
            <div className="text-xs text-[#8e8e93] truncate max-w-[260px]" title={repoPath}>
              {repoName || 'No repository selected'}
            </div>
          </div>
        </div>

        <button
          onClick={onOpenFolder}
          disabled={isScanning}
          className="ml-2 flex items-center space-x-1.5 px-2.5 py-1.5 text-xs font-medium rounded-md bg-[#28282d] hover:bg-[#34343a] text-[#e4e4e7] border border-[#3d3d44] transition-colors"
          title="Open Git repository or directory"
        >
          <FolderOpen className="w-3.5 h-3.5 text-[#0a84ff]" />
          <span>Open Repo...</span>
        </button>

        <button
          onClick={onRescan}
          disabled={isScanning || isSample}
          className={`p-1.5 text-xs rounded-md border transition-colors ${
            isSample
              ? 'bg-[#202025] text-[#52525b] border-[#2c2c34] cursor-not-allowed opacity-50'
              : 'bg-[#28282d] hover:bg-[#34343a] text-[#a1a1aa] hover:text-white border-[#3d3d44]'
          }`}
          title={isSample ? 'Open a real repository to enable rescan' : 'Rescan current repository (⌘R)'}
        >
          <RefreshCw className={`w-3.5 h-3.5 ${isScanning ? 'animate-spin text-[#0a84ff]' : ''}`} />
        </button>
      </div>

      {/* Middle: Metric Mode Switcher (LOC vs File Size) */}
      <div className="flex items-center bg-[#131315] p-1 rounded-lg border border-[#2d2d31]">
        <button
          onClick={() => onMetricModeChange('loc')}
          className={`flex items-center space-x-1.5 px-3 py-1 rounded-md text-xs font-medium transition-all ${
            metricMode === 'loc'
              ? 'bg-[#0a84ff] text-white shadow-sm'
              : 'text-[#a1a1aa] hover:text-[#f4f4f5]'
          }`}
        >
          <Code2 className="w-3.5 h-3.5" />
          <span>Lines of Code (LOC)</span>
        </button>
        <button
          onClick={() => onMetricModeChange('size')}
          className={`flex items-center space-x-1.5 px-3 py-1 rounded-md text-xs font-medium transition-all ${
            metricMode === 'size'
              ? 'bg-[#0a84ff] text-white shadow-sm'
              : 'text-[#a1a1aa] hover:text-[#f4f4f5]'
          }`}
        >
          <HardDrive className="w-3.5 h-3.5" />
          <span>File Size</span>
        </button>
      </div>

      {/* Right: Search, Color Mode & Tree Sort Selector */}
      <div className="flex items-center space-x-2">
        {/* Color Overlay Mode Switcher */}
        <div className="flex items-center space-x-1.5 bg-[#25252a] px-2 py-1 rounded-md border border-[#38383f] text-xs text-[#a1a1aa]">
          <Palette className="w-3 h-3 text-[#71717a]" />
          <span className="text-[11px] text-[#71717a]">Color:</span>
          <select
            value={colorMode}
            onChange={(e) => onColorModeChange(e.target.value as ColorMode)}
            className="bg-transparent text-white font-medium focus:outline-none cursor-pointer"
          >
            <option value="language" className="bg-[#1c1c1e] text-white">Language</option>
            <option value="churn" className="bg-[#1c1c1e] text-white">Git Churn (Hotspots)</option>
            <option value="age" className="bg-[#1c1c1e] text-white">Code Age (Freshness)</option>
          </select>
        </div>

        {/* Tree Sort selector */}
        <div className="flex items-center space-x-1.5 bg-[#25252a] px-2 py-1 rounded-md border border-[#38383f] text-xs text-[#a1a1aa]">
          <ArrowUpDown className="w-3 h-3 text-[#71717a]" />
          <span className="text-[11px] text-[#71717a]">Sort Tree:</span>
          <select
            value={sortField}
            onChange={(e) => onSortFieldChange(e.target.value as SortField)}
            className="bg-transparent text-white font-medium focus:outline-none cursor-pointer"
          >
            <option value="loc" className="bg-[#1c1c1e] text-white">LOC (Default)</option>
            <option value="size" className="bg-[#1c1c1e] text-white">File Size</option>
            <option value="name" className="bg-[#1c1c1e] text-white">Name</option>
          </select>
        </div>

        {/* Search */}
        <div className="relative">
          <Search className="w-3.5 h-3.5 text-[#71717a] absolute left-2.5 top-1/2 -translate-y-1/2" />
          <input
            type="text"
            placeholder="Filter files..."
            value={searchQuery}
            onChange={(e) => onSearchChange(e.target.value)}
            className="w-40 focus:w-56 transition-all text-xs bg-[#25252a] text-[#f4f4f5] pl-8 pr-2.5 py-1.5 rounded-md border border-[#38383f] placeholder-[#71717a] focus:outline-none focus:border-[#0a84ff]"
          />
        </div>
      </div>
    </header>
  );
};

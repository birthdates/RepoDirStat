import React, { useState, useEffect } from 'react';
import { Header } from './components/Header';
import { TreeSidebar } from './components/TreeSidebar';
import { TreemapView } from './components/TreemapView';
import { InspectorSidebar } from './components/InspectorSidebar';
import { FileNode, MetricMode, ScanResult, SortField, ColorMode } from './types';
import { SAMPLE_SCAN_RESULT } from './utils/mockData';
import {
  scanRepository,
  selectRepositoryFolder,
  isTauriEnvironment,
} from './services/tauri';
import { formatBytes, formatNumber } from './utils/formatters';
import { CheckCircle2, Loader2, Sparkles } from 'lucide-react';

export const App: React.FC = () => {
  const [scanResult, setScanResult] = useState<ScanResult>(SAMPLE_SCAN_RESULT);
  const [selectedNode, setSelectedNode] = useState<FileNode | null>(SAMPLE_SCAN_RESULT.root);
  const [isSample, setIsSample] = useState<boolean>(true);
  const [metricMode, setMetricMode] = useState<MetricMode>('loc');
  const [colorMode, setColorMode] = useState<ColorMode>('language');
  const [sortField, setSortField] = useState<SortField>('loc');
  const [searchQuery, setSearchQuery] = useState<string>('');
  const [hideNonCode, setHideNonCode] = useState<boolean>(false);
  const [isScanning, setIsScanning] = useState<boolean>(false);
  const [statusMessage, setStatusMessage] = useState<string>('Ready');

  // Initial startup: do NOT auto-scan "." because in a bundled app,
  // "." points to root "/" or "~", which triggers OS permission dialogs for every directory on the Mac.
  // Instead, start ready with the instant sample data until the user selects a repository.
  useEffect(() => {
    setStatusMessage('Ready — Click "Open Repo..." or press ⌘O to select a repository');
  }, []);

  const handleOpenFolder = async () => {
    try {
      const selectedPath = await selectRepositoryFolder();
      if (!selectedPath) return;

      setIsScanning(true);
      setStatusMessage(`Scanning ${selectedPath}...`);
      const result = await scanRepository(selectedPath, true);
      setScanResult(result);
      setSelectedNode(result.root);
      setIsSample(false);
      setStatusMessage(`Scanned ${formatNumber(result.total_files)} files in ${result.scan_time_ms}ms`);
    } catch (err) {
      console.error('Scan failed:', err);
      setStatusMessage(`Scan failed: ${String(err)}`);
    } finally {
      setIsScanning(false);
    }
  };

  const handleRescan = async () => {
    if (!scanResult.repo_path) return;
    try {
      setIsScanning(true);
      setStatusMessage(`Rescanning ${scanResult.repo_name}...`);
      const result = await scanRepository(scanResult.repo_path, true);
      setScanResult(result);
      setSelectedNode(result.root);
      setStatusMessage(`Scanned in ${result.scan_time_ms}ms`);
    } catch (err) {
      console.error('Rescan failed:', err);
      setStatusMessage(`Rescan failed: ${String(err)}`);
    } finally {
      setIsScanning(false);
    }
  };

  // Listen to native OS menu events (File -> Open Folder, Rescan, etc.)
  useEffect(() => {
    let unlistenFunctions: (() => void)[] = [];
    async function setupMenuListeners() {
      if (await isTauriEnvironment()) {
        try {
          const { listen } = await import('@tauri-apps/api/event');
          const uOpen = await listen('menu-open-folder', () => {
            handleOpenFolder();
          });
          const uRescan = await listen('menu-rescan', () => {
            handleRescan();
          });
          const uMode = await listen<MetricMode>('menu-metric-mode', (e) => {
            setMetricMode(e.payload);
          });
          const uSort = await listen<SortField>('menu-sort-field', (e) => {
            setSortField(e.payload);
          });
          const uCopy = await listen('menu-copy-path', () => {
            if (selectedNode) {
              const cleanRepo = (scanResult.repo_path || '').replace(/\/+$/, '');
              const cleanNode = (selectedNode.path || '').replace(/^\/+/, '');
              const fullPath = cleanNode ? (cleanRepo ? `${cleanRepo}/${cleanNode}` : cleanNode) : cleanRepo;
              navigator.clipboard.writeText(fullPath || '/');
            }
          });
          const uHide = await listen('menu-toggle-hide-non-code', () => {
            setHideNonCode((prev) => !prev);
          });
          const uResetZoom = await listen('menu-reset-zoom', () => {
            setSelectedNode(scanResult.root);
          });
          unlistenFunctions = [uOpen, uRescan, uMode, uSort, uCopy, uHide, uResetZoom];
        } catch (err) {
          console.error('Menu event listener setup failed:', err);
        }
      }
    }
    setupMenuListeners();
    return () => {
      unlistenFunctions.forEach((fn) => fn());
    };
  }, [selectedNode, scanResult.repo_path]);

  return (
    <div className="flex flex-col h-screen w-screen bg-[#161618] text-[#f5f5f7] overflow-hidden">
      {/* Top Header / Toolbar */}
      <Header
        repoName={scanResult.repo_name}
        repoPath={scanResult.repo_path}
        metricMode={metricMode}
        onMetricModeChange={setMetricMode}
        colorMode={colorMode}
        onColorModeChange={setColorMode}
        sortField={sortField}
        onSortFieldChange={setSortField}
        searchQuery={searchQuery}
        onSearchChange={setSearchQuery}
        onOpenFolder={handleOpenFolder}
        onRescan={handleRescan}
        isScanning={isScanning}
        isSample={isSample}
      />

      {/* Main Workspace Body: 3-column split */}
      <div className="flex-1 flex overflow-hidden">
        {/* Left Pane: Hierarchical Tree Structure */}
        <TreeSidebar
          root={scanResult.root}
          selectedNode={selectedNode}
          onSelectNode={setSelectedNode}
          metricMode={metricMode}
          sortField={sortField}
          totalLoc={scanResult.total_loc}
          totalSize={scanResult.total_size}
          searchQuery={searchQuery}
          hideNonCode={hideNonCode}
          onToggleHideNonCode={() => setHideNonCode((prev) => !prev)}
        />

        {/* Center Pane: Squarified Treemap Visualization */}
        <TreemapView
          root={scanResult.root}
          selectedNode={selectedNode}
          onSelectNode={setSelectedNode}
          metricMode={metricMode}
          totalLoc={scanResult.total_loc}
          colorMode={colorMode}
        />

        {/* Right Pane: Inspector & Breakdown Panel */}
        <InspectorSidebar
          selectedNode={selectedNode}
          languages={scanResult.languages}
          categories={scanResult.categories}
          totalLoc={scanResult.total_loc}
          totalSize={scanResult.total_size}
          repoPath={scanResult.repo_path}
          isSample={isSample}
        />
      </div>

      {/* Bottom Status Bar (WinDirStat / MacDirStat style) */}
      <footer className="h-6 bg-[#1a1a1d] border-t border-[#2d2d31] flex items-center justify-between px-3 text-[11px] text-[#8e8e93] select-none shrink-0 font-mono">
        <div className="flex items-center space-x-2">
          {isScanning ? (
            <span className="flex items-center text-[#0a84ff]">
              <Loader2 className="w-3 h-3 animate-spin mr-1.5" />
              {statusMessage}
            </span>
          ) : (
            <span className="flex items-center text-[#30d158]">
              <CheckCircle2 className="w-3 h-3 mr-1.5" />
              {statusMessage}
            </span>
          )}
        </div>

        <div className="flex items-center space-x-4">
          <div className="flex items-center space-x-1.5">
            <span className="text-[#71717a]">Metric:</span>
            <span className="text-white font-medium">
              {metricMode === 'loc' ? 'Lines of Code (Non-blank)' : 'File Size'}
            </span>
          </div>
          <div className="text-[#71717a] hidden sm:block">
            Total: <span className="text-white">{formatNumber(scanResult.total_loc)} LOC</span> /{' '}
            <span className="text-white">{formatBytes(scanResult.total_size)}</span>
          </div>
          <div className="flex items-center space-x-1 text-[#71717a]">
            <Sparkles className="w-3 h-3 text-[#0a84ff]" />
            <span>RepoDirStat</span>
          </div>
        </div>
      </footer>
    </div>
  );
};

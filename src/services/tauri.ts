import { ScanResult } from '../types';
import { SAMPLE_SCAN_RESULT } from '../utils/mockData';

export async function isTauriEnvironment(): Promise<boolean> {
  // @ts-expect-error Tauri injects __TAURI_INTERNALS__ in window
  return typeof window !== 'undefined' && Boolean(window.__TAURI_INTERNALS__);
}

export async function scanRepository(path: string, respectGitignore = true): Promise<ScanResult> {
  if (await isTauriEnvironment()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      const result = await invoke<ScanResult>('scan_repository', {
        path,
        respectGitignore,
      });
      return result;
    } catch (err) {
      console.error('Tauri scan_repository failed:', err);
      throw err;
    }
  }

  // Fallback for browser preview
  console.info('Running in browser mode: using sample data');
  return new Promise((resolve) => {
    setTimeout(() => {
      resolve(SAMPLE_SCAN_RESULT);
    }, 400);
  });
}

export async function selectRepositoryFolder(): Promise<string | null> {
  if (await isTauriEnvironment()) {
    try {
      const { open } = await import('@tauri-apps/plugin-dialog');
      const selected = await open({
        directory: true,
        multiple: false,
        title: 'Select Git Repository / Directory',
      });
      if (typeof selected === 'string') {
        return selected;
      }
      return null;
    } catch (err) {
      console.error('Tauri dialog failed:', err);
      return null;
    }
  }

  // Fallback for browser: prompt for simulated path or use sample
  const folder = window.prompt('Enter path to git repository (or click OK for sample):', '/Users/liam/Documents/GitHub/RepoDirStat');
  return folder || null;
}

export async function revealInFileManager(path: string): Promise<void> {
  if (await isTauriEnvironment()) {
    try {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('reveal_in_file_manager', { path });
    } catch (err) {
      console.error('reveal_in_file_manager error:', err);
      alert(`Could not reveal file: ${String(err)}`);
    }
  } else {
    alert(`File Manager Reveal: ${path}`);
  }
}

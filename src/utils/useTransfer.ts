import { useEffect, useRef, useState } from 'react';
import type { DownloadProgressEvent } from '../types';
import { SpeedMeter, formatTransfer } from './transfer';

/** Text about a running download of the game. It goes on when nothing arrives, so a stalled one is seen at once. */
export function useTransferText(progress: DownloadProgressEvent | null): string {
  const meter = useRef(new SpeedMeter());
  const key = progress?.phase === 'downloading' ? progress.assetName : null;
  const [, tick] = useState(0);

  useEffect(() => {
    meter.current = new SpeedMeter();
    if (key === null) return;
    const timer = window.setInterval(() => tick((n) => n + 1), 500);
    return () => window.clearInterval(timer);
  }, [key]);

  useEffect(() => {
    if (progress?.phase === 'downloading') meter.current.add(progress.downloadedBytes, performance.now());
  }, [progress]);

  if (!progress || progress.phase !== 'downloading') return '';
  return formatTransfer(progress.downloadedBytes, progress.totalBytes, meter.current.speed(performance.now()) ?? progress.speedBytesPerSec ?? null);
}

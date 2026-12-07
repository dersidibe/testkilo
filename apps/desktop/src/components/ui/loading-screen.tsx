'use client';

import { useLoadingStore } from '@/stores/loading-store';
import { Loader2 } from 'lucide-react';
import { cn } from '@/utils/cn';

export function LoadingScreen() {
  const { isLoading, message } = useLoadingStore();

  if (!isLoading) return null;

  return (
    <div
      className={cn(
        'fixed inset-0 z-[100] flex items-center justify-center bg-background/80 backdrop-blur-sm',
        'animate-fade-in'
      )}
      role="status"
      aria-live="polite"
      aria-label={message || 'Loading'}
    >
      <div className="flex flex-col items-center gap-4 bg-card p-6 rounded-lg border shadow-lg">
        <Loader2 className="h-8 w-8 text-primary animate-spin" aria-hidden="true" />
        {message && <p className="text-sm text-muted-foreground">{message}</p>}
      </div>
    </div>
  );
}
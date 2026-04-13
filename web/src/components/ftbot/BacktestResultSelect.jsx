import { useState } from 'react';
import { Pencil, Trash2, Check } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import { BacktestResultSelectEntry } from './BacktestResultSelectEntry';

export function BacktestResultSelect({
  backtestHistory = {},
  selectedBacktestResultKey = '',
  canUseModify = false,
  onSelectionChange,
  onRemoveResult,
  onUpdateResult,
}) {
  const [editingKey, setEditingKey] = useState(null);
  const [editNotes, setEditNotes] = useState('');

  function startEdit(key, result) {
    setEditingKey(key);
    setEditNotes(result?.metadata?.notes ?? '');
  }

  function confirmEdit(key, result) {
    onUpdateResult?.({
      run_id: key,
      notes: editNotes,
      filename: result?.metadata?.filename ?? '',
      strategy: result?.metadata?.strategyName ?? '',
    });
    setEditingKey(null);
  }

  const entries = Object.entries(backtestHistory);

  return (
    <div className="flex flex-col items-stretch min-w-56 max-w-80">
      <h3 className="font-bold text-lg px-1 mb-1">Available results:</h3>
      <ul className="divide-y divide-border border border-border rounded text-sm">
        {entries.map(([key, result]) => (
          <li
            key={key}
            className={cn(
              'flex items-center justify-between gap-1 py-1 px-1 cursor-pointer hover:bg-accent transition-colors',
              key === selectedBacktestResultKey && 'bg-primary text-primary-foreground',
            )}
            onClick={() => onSelectionChange?.(key)}
          >
            {editingKey === key ? (
              <>
                <textarea
                  className="flex-1 text-xs border rounded p-1 bg-background text-foreground min-h-[48px]"
                  value={editNotes}
                  placeholder="Notes…"
                  onChange={(e) => setEditNotes(e.target.value)}
                  onClick={(e) => e.stopPropagation()}
                />
                <Button
                  size="icon"
                  variant="ghost"
                  className="h-6 w-6 shrink-0"
                  title="Confirm"
                  onClick={(e) => { e.stopPropagation(); confirmEdit(key, result); }}
                >
                  <Check className="h-3 w-3" />
                </Button>
              </>
            ) : (
              <>
                <BacktestResultSelectEntry backtestResult={result} />
                <div className="flex shrink-0 gap-0.5">
                  {canUseModify && (
                    <Button
                      size="icon"
                      variant="ghost"
                      className="h-6 w-6"
                      title="Edit notes"
                      onClick={(e) => { e.stopPropagation(); startEdit(key, result); }}
                    >
                      <Pencil className="h-3 w-3" />
                    </Button>
                  )}
                  <Button
                    size="icon"
                    variant="ghost"
                    className="h-6 w-6 text-destructive hover:text-destructive"
                    title="Remove from UI"
                    onClick={(e) => { e.stopPropagation(); onRemoveResult?.(key); }}
                  >
                    <Trash2 className="h-3 w-3" />
                  </Button>
                </div>
              </>
            )}
          </li>
        ))}
        {entries.length === 0 && (
          <li className="px-2 py-3 text-muted-foreground text-xs">No results loaded.</li>
        )}
      </ul>
    </div>
  );
}

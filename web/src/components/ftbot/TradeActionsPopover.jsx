import { useState, useRef, useEffect } from 'react';
import { MoreHorizontal, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { cn } from '@/lib/utils';
import { TradeActions } from './TradeActions';

export function TradeActionsPopover({
  trade,
  botId,
  enableForceEntry = false,
  onForceExit,
  onForceExitPartial,
  onCancelOpenOrder,
  onReloadTrade,
  onDeleteTrade,
  onForceEntry,
}) {
  const [open, setOpen] = useState(false);
  const ref = useRef(null);

  useEffect(() => {
    if (!open) return;
    function handler(e) {
      if (ref.current && !ref.current.contains(e.target)) setOpen(false);
    }
    document.addEventListener('mousedown', handler);
    return () => document.removeEventListener('mousedown', handler);
  }, [open]);

  function wrap(fn) {
    return (...args) => { setOpen(false); fn?.(...args); };
  }

  return (
    <div className="relative inline-block" ref={ref}>
      <Button
        size="icon"
        variant="secondary"
        className="h-6 w-6"
        title="Actions"
        onClick={() => setOpen((v) => !v)}
      >
        <MoreHorizontal className="h-3 w-3" />
      </Button>

      {open && (
        <div className={cn(
          'absolute z-50 right-0 top-7 bg-popover border border-border rounded shadow-md p-2 min-w-44',
        )}>
          <div className="flex items-center justify-between mb-1">
            <span className="text-xs font-semibold text-muted-foreground">
              Actions for {trade?.pair}
            </span>
            <Button size="icon" variant="ghost" className="h-5 w-5" onClick={() => setOpen(false)}>
              <X className="h-3 w-3" />
            </Button>
          </div>
          <TradeActions
            trade={trade}
            botId={botId}
            enableForceEntry={enableForceEntry}
            onForceExit={wrap(onForceExit)}
            onForceExitPartial={wrap(onForceExitPartial)}
            onCancelOpenOrder={wrap(onCancelOpenOrder)}
            onReloadTrade={wrap(onReloadTrade)}
            onDeleteTrade={wrap(onDeleteTrade)}
            onForceEntry={wrap(onForceEntry)}
          />
        </div>
      )}
    </div>
  );
}

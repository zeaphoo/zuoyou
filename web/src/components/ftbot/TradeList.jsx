import { useState } from 'react';
import { MoreHorizontal, Trash2, LogOut, RefreshCw, XCircle, TrendingUp } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Input } from '@/components/ui/input';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogFooter,
  DialogTitle,
  DialogDescription,
} from '@/components/ui/dialog';
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { ScrollArea } from '@/components/ui/scroll-area';
import { cn } from '@/lib/utils';
import { useBotStore } from '@/stores/botStore';
import { ForceExitForm } from './ForceExitForm';
import { ForceEntryForm } from './ForceEntryForm';

function fmt(n, d = 4) {
  if (n == null) return '—';
  return Number(n).toFixed(d).replace(/\.?0+$/, '');
}
function fmtPct(r) {
  if (r == null) return '—';
  const pct = r * 100;
  return `${pct >= 0 ? '+' : ''}${pct.toFixed(2)}%`;
}
function fmtDate(ts) {
  if (!ts) return '—';
  return new Date(ts).toLocaleDateString();
}

export function TradeList({
  trades = [],
  activeTrades = false,
  multiBotView = false,
  showFilter = false,
  emptyText = 'No trades.',
  botId,
  onTradeClick,
  selectedTradeId,
}) {
  const { bots, forceExit, deleteTrade, cancelOpenOrder, reloadTrade } = useBotStore();
  const bot = bots[botId];
  const botState = bot?.botState;

  const [filterText, setFilterText] = useState('');
  const [confirmDialog, setConfirmDialog] = useState(null);
  const [forceExitTrade, setForceExitTrade] = useState(null);
  const [increasePositionTrade, setIncreasePositionTrade] = useState(null);
  const [loading, setLoading] = useState(false);

  const forceEntryEnabled = botState?.force_entry_enable || false;

  const filtered = trades.filter((t) => {
    if (!filterText) return true;
    const q = filterText.toLowerCase();
    return (
      t.pair?.toLowerCase().includes(q) ||
      t.exit_reason?.toLowerCase().includes(q) ||
      t.enter_tag?.toLowerCase().includes(q) ||
      (multiBotView && t.botName?.toLowerCase().includes(q))
    );
  });

  const askConfirm = (title, description, action) =>
    setConfirmDialog({ title, description, action });

  const runConfirm = async () => {
    if (!confirmDialog) return;
    setLoading(true);
    try {
      await confirmDialog.action();
    } finally {
      setLoading(false);
      setConfirmDialog(null);
    }
  };

  return (
    <div className="flex flex-col h-full">
      {showFilter && (
        <div className="px-2 pt-2 pb-1">
          <Input
            placeholder="Filter trades…"
            value={filterText}
            onChange={(e) => setFilterText(e.target.value)}
            className="h-7 text-xs"
          />
        </div>
      )}

      <ScrollArea className="flex-1">
        {filtered.length === 0 ? (
          <p className="text-sm text-muted-foreground text-center py-6">{emptyText}</p>
        ) : (
          <table className="w-full text-xs">
            <thead>
              <tr className="border-b text-muted-foreground">
                {multiBotView && <th className="text-left px-1 py-1">Bot</th>}
                <th className="text-left px-1 py-1">ID</th>
                <th className="text-left px-1 py-1">Pair</th>
                <th className="text-right px-1 py-1">Amount</th>
                <th className="text-right px-1 py-1">Open Rate</th>
                <th className="text-right px-1 py-1">
                  {activeTrades ? 'Cur. Rate' : 'Close Rate'}
                </th>
                <th className="text-right px-1 py-1">Profit %</th>
                <th className="text-right px-1 py-1">Open</th>
                {!activeTrades && <th className="text-right px-1 py-1">Close</th>}
                {activeTrades && botId && <th className="px-1 py-1"></th>}
              </tr>
            </thead>
            <tbody>
              {filtered.map((trade) => {
                const profitRatio = trade.profit_ratio ?? trade.profit_factor;
                const isSelected = trade.trade_id === selectedTradeId;
                const hasOpenOrder = trade.open_order_id || trade.has_open_orders;
                return (
                  <tr
                    key={`${trade.botId || botId}-${trade.trade_id}`}
                    className={cn(
                      'border-b border-border/40 hover:bg-accent/50 cursor-pointer',
                      isSelected && 'bg-accent'
                    )}
                    onClick={() => onTradeClick?.(trade)}
                  >
                    {multiBotView && (
                      <td className="px-1 py-1 truncate max-w-[60px]" title={trade.botName}>
                        {trade.botName}
                      </td>
                    )}
                    <td className="px-1 py-1">
                      {trade.trade_id}
                      {trade.trading_mode !== 'spot' && (
                        <span className="ml-1 text-muted-foreground">
                          {trade.is_short ? 'S' : 'L'}
                        </span>
                      )}
                    </td>
                    <td className="px-1 py-1 font-medium">
                      {trade.pair}
                      {hasOpenOrder ? '*' : ''}
                    </td>
                    <td className="px-1 py-1 text-right">{fmt(trade.amount)}</td>
                    <td className="px-1 py-1 text-right">{fmt(trade.open_rate)}</td>
                    <td className="px-1 py-1 text-right">
                      {fmt(activeTrades ? trade.current_rate : trade.close_rate)}
                    </td>
                    <td className={cn('px-1 py-1 text-right font-medium',
                      profitRatio >= 0 ? 'text-green-500' : 'text-red-500'
                    )}>
                      {fmtPct(profitRatio)}
                    </td>
                    <td className="px-1 py-1 text-right">{fmtDate(trade.open_timestamp)}</td>
                    {!activeTrades && (
                      <td className="px-1 py-1 text-right">{fmtDate(trade.close_timestamp)}</td>
                    )}
                    {activeTrades && botId && (
                      <td className="px-1 py-1" onClick={(e) => e.stopPropagation()}>
                        <DropdownMenu>
                          <DropdownMenuTrigger asChild>
                            <Button variant="ghost" size="icon" className="h-6 w-6">
                              <MoreHorizontal className="h-3 w-3" />
                            </Button>
                          </DropdownMenuTrigger>
                          <DropdownMenuContent align="end">
                            <DropdownMenuItem
                              onClick={() => setForceExitTrade(trade)}
                            >
                              <LogOut className="mr-2 h-3 w-3" />
                              Force Exit
                            </DropdownMenuItem>
                            {forceEntryEnabled && (
                              <DropdownMenuItem
                                onClick={() => setIncreasePositionTrade(trade)}
                              >
                                <TrendingUp className="mr-2 h-3 w-3" />
                                Increase Position
                              </DropdownMenuItem>
                            )}
                            {hasOpenOrder && (
                              <DropdownMenuItem
                                onClick={() =>
                                  askConfirm(
                                    'Cancel Open Order',
                                    `Cancel open order for trade ${trade.trade_id} (${trade.pair})?`,
                                    () => cancelOpenOrder(botId, trade.trade_id)
                                  )
                                }
                              >
                                <XCircle className="mr-2 h-3 w-3" />
                                Cancel Order
                              </DropdownMenuItem>
                            )}
                            <DropdownMenuItem
                              onClick={() =>
                                askConfirm(
                                  'Reload Trade',
                                  `Reload trade ${trade.trade_id} from exchange?`,
                                  () => reloadTrade(botId, trade.trade_id)
                                )
                              }
                            >
                              <RefreshCw className="mr-2 h-3 w-3" />
                              Reload
                            </DropdownMenuItem>
                            <DropdownMenuSeparator />
                            <DropdownMenuItem
                              className="text-destructive"
                              onClick={() =>
                                askConfirm(
                                  'Delete Trade',
                                  `Really delete trade ${trade.trade_id} (${trade.pair})? This removes it from the database.`,
                                  () => deleteTrade(botId, trade.trade_id)
                                )
                              }
                            >
                              <Trash2 className="mr-2 h-3 w-3" />
                              Delete
                            </DropdownMenuItem>
                          </DropdownMenuContent>
                        </DropdownMenu>
                      </td>
                    )}
                  </tr>
                );
              })}
            </tbody>
          </table>
        )}
      </ScrollArea>

      {/* Confirm dialog */}
      <Dialog open={!!confirmDialog} onOpenChange={(o) => !o && setConfirmDialog(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{confirmDialog?.title}</DialogTitle>
            <DialogDescription>{confirmDialog?.description}</DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="outline" disabled={loading} onClick={() => setConfirmDialog(null)}>
              Cancel
            </Button>
            <Button variant="destructive" onClick={runConfirm} disabled={loading}>
              {loading ? 'Please wait…' : 'Confirm'}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      {/* Force Exit modal */}
      <ForceExitForm
        open={!!forceExitTrade}
        onOpenChange={(o) => !o && setForceExitTrade(null)}
        trade={forceExitTrade}
        botId={botId}
      />

      {/* Increase position modal */}
      <ForceEntryForm
        open={!!increasePositionTrade}
        onOpenChange={(o) => !o && setIncreasePositionTrade(null)}
        botId={botId}
        pair={increasePositionTrade?.pair}
        positionIncrease
      />
    </div>
  );
}

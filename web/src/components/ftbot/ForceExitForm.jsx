import { useState, useEffect } from 'react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogFooter,
  DialogTitle,
  DialogDescription,
} from '@/components/ui/dialog';
import { useBotStore } from '@/stores/botStore';

export function ForceExitForm({ open, onOpenChange, trade, botId }) {
  const { bots, forceExit } = useBotStore();
  const bot = bots[botId];

  const [amount, setAmount] = useState('');
  const [price, setPrice] = useState('');
  const [orderType, setOrderType] = useState('limit');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const botState = bot?.botState;
  const stakeCurrencyDecimals = botState?.stake_currency_decimals ?? 3;

  useEffect(() => {
    if (open && trade) {
      setAmount(String(trade.amount || ''));
      setPrice('');
      setError('');
      const defaultOrderType =
        botState?.order_types?.force_exit ||
        botState?.order_types?.exit ||
        'limit';
      setOrderType(defaultOrderType);
    }
  }, [open, trade]);

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!trade) return;
    setError('');
    setLoading(true);
    try {
      const payload = { tradeid: String(trade.trade_id) };
      if (orderType) payload.ordertype = orderType;
      if (amount && parseFloat(amount) !== trade.amount) {
        payload.amount = parseFloat(amount);
      }
      if (price && orderType === 'limit') payload.price = parseFloat(price);

      await forceExit(botId, payload);
      onOpenChange(false);
    } catch (e) {
      setError(e?.response?.data?.error || e?.message || 'Force exit failed');
    } finally {
      setLoading(false);
    }
  };

  if (!trade) return null;

  const baseCurrency = trade.base_currency || trade.pair?.split('/')[0] || '';
  const estimatedValue =
    amount && trade.current_rate
      ? (parseFloat(amount) * trade.current_rate).toFixed(stakeCurrencyDecimals)
      : null;

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>Force Exit Trade #{trade.trade_id}</DialogTitle>
          <DialogDescription>
            Exiting {trade.pair}. Currently owning {trade.amount} {baseCurrency}.
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit} className="space-y-4">
          <div className="space-y-1">
            <Label htmlFor="fex-amount">
              Amount in {baseCurrency} (optional)
              {estimatedValue && (
                <span className="ml-2 text-xs text-muted-foreground italic">
                  ≈ {estimatedValue} {trade.quote_currency}
                </span>
              )}
            </Label>
            <Input
              id="fex-amount"
              type="number"
              step="any"
              min="0"
              max={trade.amount}
              value={amount}
              onChange={(e) => setAmount(e.target.value)}
            />
            <input
              type="range"
              className="w-full accent-primary"
              min="0"
              max={trade.amount}
              step={trade.amount_precision ?? 0.000001}
              value={amount || 0}
              onChange={(e) => setAmount(e.target.value)}
            />
          </div>

          <div className="space-y-1">
            <Label>Order Type</Label>
            <div className="flex gap-2">
              {['limit', 'market'].map((t) => (
                <Button
                  key={t}
                  type="button"
                  size="sm"
                  variant={orderType === t ? 'default' : 'outline'}
                  onClick={() => setOrderType(t)}
                  className="flex-1 capitalize"
                >
                  {t}
                </Button>
              ))}
            </div>
          </div>

          <div className="space-y-1">
            <Label htmlFor="fex-price">
              Price (optional, limit only)
            </Label>
            <Input
              id="fex-price"
              type="number"
              step="any"
              min="0"
              value={price}
              onChange={(e) => setPrice(e.target.value)}
              disabled={orderType !== 'limit'}
              placeholder="Leave empty for current price"
            />
          </div>

          {error && <p className="text-sm text-destructive">{error}</p>}
        </form>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Cancel
          </Button>
          <Button variant="destructive" onClick={handleSubmit} disabled={loading}>
            {loading ? 'Exiting…' : 'Exit Position'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

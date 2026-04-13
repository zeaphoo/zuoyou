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
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { useBotStore } from '@/stores/botStore';

export function ForceEntryForm({ open, onOpenChange, botId, pair: initialPair = '', positionIncrease = false }) {
  const { bots, forceEnter } = useBotStore();
  const bot = bots[botId];

  const [pair, setPair] = useState(initialPair);
  const [price, setPrice] = useState('');
  const [stakeAmount, setStakeAmount] = useState('');
  const [leverage, setLeverage] = useState('');
  const [orderType, setOrderType] = useState('limit');
  const [orderSide, setOrderSide] = useState('long');
  const [enterTag, setEnterTag] = useState('force_entry');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState('');

  const botState = bot?.botState;
  const shortAllowed = botState?.short_allowed || false;
  const stakeCurrency = botState?.stake_currency || 'USDT';

  useEffect(() => {
    if (open) {
      setPair(initialPair || '');
      setPrice('');
      setStakeAmount('');
      setLeverage('');
      setEnterTag('force_entry');
      setError('');
      const defaultOrderType =
        botState?.order_types?.force_entry ||
        botState?.order_types?.forcebuy ||
        botState?.order_types?.entry ||
        botState?.order_types?.buy ||
        'limit';
      setOrderType(defaultOrderType);
    }
  }, [open, initialPair]);

  const handleSubmit = async (e) => {
    e.preventDefault();
    if (!pair.trim()) {
      setError('Pair is required');
      return;
    }
    setError('');
    setLoading(true);
    try {
      const payload = { pair: pair.trim() };
      if (price) payload.price = parseFloat(price);
      if (stakeAmount) payload.stakeamount = parseFloat(stakeAmount);
      if (leverage) payload.leverage = parseFloat(leverage);
      if (orderType) payload.ordertype = orderType;
      if (shortAllowed) payload.side = orderSide;
      if (enterTag) payload.entry_tag = enterTag;

      await forceEnter(botId, payload);
      onOpenChange(false);
    } catch (e) {
      setError(e?.response?.data?.error || e?.message || 'Force entry failed');
    } finally {
      setLoading(false);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="sm:max-w-md">
        <DialogHeader>
          <DialogTitle>
            {positionIncrease ? `Increase position for ${initialPair}` : 'Force Enter Trade'}
          </DialogTitle>
          <DialogDescription>
            Immediately enter a trade. Exits are handled by strategy rules.
          </DialogDescription>
        </DialogHeader>

        <form onSubmit={handleSubmit} className="space-y-4">
          {shortAllowed && (
            <div className="space-y-1">
              <Label>Direction</Label>
              <div className="flex gap-2">
                {['long', 'short'].map((s) => (
                  <Button
                    key={s}
                    type="button"
                    size="sm"
                    variant={orderSide === s ? 'default' : 'outline'}
                    onClick={() => setOrderSide(s)}
                    className="flex-1 capitalize"
                  >
                    {s}
                  </Button>
                ))}
              </div>
            </div>
          )}

          <div className="space-y-1">
            <Label htmlFor="fe-pair">Pair *</Label>
            <Input
              id="fe-pair"
              value={pair}
              onChange={(e) => setPair(e.target.value)}
              placeholder="BTC/USDT"
              disabled={positionIncrease}
              required
            />
          </div>

          <div className="space-y-1">
            <Label htmlFor="fe-price">Price (optional)</Label>
            <Input
              id="fe-price"
              type="number"
              step="any"
              min="0"
              value={price}
              onChange={(e) => setPrice(e.target.value)}
              placeholder="Leave empty for market price"
            />
          </div>

          <div className="space-y-1">
            <Label htmlFor="fe-stake">Stake amount in {stakeCurrency} (optional)</Label>
            <Input
              id="fe-stake"
              type="number"
              step="any"
              min="0"
              value={stakeAmount}
              onChange={(e) => setStakeAmount(e.target.value)}
              placeholder="Leave empty to use default"
            />
          </div>

          {shortAllowed && (
            <div className="space-y-1">
              <Label htmlFor="fe-leverage">Leverage (optional)</Label>
              <Input
                id="fe-leverage"
                type="number"
                step="1"
                min="1"
                value={leverage}
                onChange={(e) => setLeverage(e.target.value)}
                placeholder="e.g. 10"
              />
            </div>
          )}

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
            <Label htmlFor="fe-tag">Entry Tag (optional)</Label>
            <Input
              id="fe-tag"
              value={enterTag}
              onChange={(e) => setEnterTag(e.target.value)}
              placeholder="force_entry"
            />
          </div>

          {error && <p className="text-sm text-destructive">{error}</p>}
        </form>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)} disabled={loading}>
            Cancel
          </Button>
          <Button onClick={handleSubmit} disabled={loading}>
            {loading ? 'Entering…' : 'Enter Position'}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

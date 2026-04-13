import { useState } from 'react';
import { Play, Square, Pause, RotateCcw, XSquare, PlusSquare } from 'lucide-react';
import { Button } from '@/components/ui/button';
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogFooter,
  DialogTitle,
  DialogDescription,
} from '@/components/ui/dialog';
import { useBotStore } from '@/stores/botStore';
import { ForceEntryForm } from './ForceEntryForm';

export function BotControls({ botId }) {
  const { bots, startBot, stopBot, stopBuy, reloadConfig, forceExitAll } = useBotStore();
  const bot = bots[botId];
  const [confirm, setConfirm] = useState(null); // { title, description, action }
  const [forceEntryOpen, setForceEntryOpen] = useState(false);
  const [loading, setLoading] = useState(false);

  if (!bot) return null;

  const botState = bot.botState;
  const isRunning = botState?.state === 'running';
  const isTrading =
    botState?.runmode === 'live' || botState?.runmode === 'dry_run';

  const runConfirm = async () => {
    if (!confirm) return;
    setLoading(true);
    try {
      await confirm.action();
    } finally {
      setLoading(false);
      setConfirm(null);
    }
  };

  const ask = (title, description, action) =>
    setConfirm({ title, description, action });

  return (
    <>
      <div className="flex flex-row gap-1 flex-wrap">
        <Button
          size="sm"
          variant="outline"
          disabled={!isTrading || isRunning}
          title="Start Trading"
          onClick={() => ask('Start Bot', 'Start the bot trading loop?', () => startBot(botId))}
        >
          <Play className="h-4 w-4" />
        </Button>

        <Button
          size="sm"
          variant="outline"
          disabled={!isTrading || !isRunning}
          title="Stop Trading"
          onClick={() =>
            ask('Stop Bot', 'Stop the bot loop? Open trades will still be handled.', () =>
              stopBot(botId)
            )
          }
        >
          <Square className="h-4 w-4" />
        </Button>

        <Button
          size="sm"
          variant="outline"
          disabled={!isTrading || !isRunning}
          title="Pause (Stop Buy) — stop new entries but handle open trades"
          onClick={() =>
            ask(
              'Pause (Stop Entering)',
              'Freqtrade will continue to handle open trades, but will not enter new trades.',
              () => stopBuy(botId)
            )
          }
        >
          <Pause className="h-4 w-4" />
        </Button>

        <Button
          size="sm"
          variant="outline"
          disabled={!isTrading}
          title="Reload Config"
          onClick={() =>
            ask(
              'Reload Config',
              'Reload configuration including strategy, resetting all on-the-fly settings?',
              () => reloadConfig(botId)
            )
          }
        >
          <RotateCcw className="h-4 w-4" />
        </Button>

        <Button
          size="sm"
          variant="outline"
          disabled={!isTrading}
          title="Force Exit All"
          onClick={() =>
            ask('Force Exit All', 'Really force-exit ALL open trades?', () =>
              forceExitAll(botId)
            )
          }
        >
          <XSquare className="h-4 w-4" />
        </Button>

        {botState?.force_entry_enable && (
          <Button
            size="sm"
            variant="outline"
            disabled={!isTrading || !isRunning}
            title="Force Enter Trade"
            onClick={() => setForceEntryOpen(true)}
          >
            <PlusSquare className="h-4 w-4" />
          </Button>
        )}
      </div>

      <Dialog open={!!confirm} onOpenChange={(o) => !o && setConfirm(null)}>
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{confirm?.title}</DialogTitle>
            <DialogDescription>{confirm?.description}</DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="outline" disabled={loading} onClick={() => setConfirm(null)}>
              Cancel
            </Button>
            <Button variant="destructive" onClick={runConfirm} disabled={loading}>
              {loading ? 'Please wait…' : 'Confirm'}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <ForceEntryForm
        open={forceEntryOpen}
        onOpenChange={setForceEntryOpen}
        botId={botId}
      />
    </>
  );
}

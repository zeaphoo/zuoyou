import { RefreshCw } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Switch } from '@/components/ui/switch';
import { Label } from '@/components/ui/label';
import { useBotStore } from '@/stores/botStore';
import { useSettingsStore } from '@/stores/settingsStore';

export function ReloadControl() {
  const { pingAll, refreshBot, selectedBotId } = useBotStore();
  const { autoRefresh, setAutoRefresh } = useSettingsStore();

  async function handleManualRefresh() {
    if (selectedBotId) await refreshBot(selectedBotId);
    else await pingAll();
  }

  return (
    <div className="flex items-center gap-1.5">
      <Switch
        id="auto-refresh"
        checked={autoRefresh ?? true}
        onCheckedChange={setAutoRefresh}
        className="scale-75"
      />
      <Label htmlFor="auto-refresh" className="text-xs cursor-pointer select-none">
        Auto Refresh
      </Label>
      <Button
        size="icon"
        variant="outline"
        className="h-7 w-7"
        title="Refresh all bots now"
        onClick={handleManualRefresh}
      >
        <RefreshCw className="h-3 w-3" />
      </Button>
    </div>
  );
}

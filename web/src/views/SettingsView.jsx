import { useState } from 'react';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import { Select, SelectContent, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { useSettingsStore } from '@/stores/settingsStore';
import { useLayoutStore } from '@/stores/layoutStore';
import { useBotStore } from '@/stores/botStore';
import { useColorStore, ColorPreferences } from '@/stores/colorStore';
import { availableBacktestMetrics } from '@/utils/backtestMetrics';

const timezones = Intl.supportedValuesOf?.('timeZone') || [
  'UTC', 'America/New_York', 'Europe/London', 'Europe/Berlin', 'Asia/Tokyo', 'Asia/Shanghai',
];

function SettingRow({ label, description, children }) {
  return (
    <div className="flex items-center justify-between gap-4">
      <div className="space-y-0.5 flex-1">
        <Label>{label}</Label>
        {description && <p className="text-sm text-muted-foreground">{description}</p>}
      </div>
      {children}
    </div>
  );
}

function BotRenameSection() {
  const { bots, selectedBotId, updateBotStatus } = useBotStore();
  const bot = bots[selectedBotId];
  const [name, setName] = useState(bot?.name || '');
  const [saved, setSaved] = useState(false);

  if (!bot) return null;

  const handleSave = () => {
    updateBotStatus(selectedBotId, { name: name.trim() || bot.name });
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  return (
    <Card>
      <CardHeader>
        <CardTitle>Bot Name</CardTitle>
        <CardDescription>Rename the currently selected bot</CardDescription>
      </CardHeader>
      <CardContent className="space-y-2">
        <div className="flex gap-2">
          <Input
            value={name}
            onChange={(e) => { setName(e.target.value); setSaved(false); }}
            placeholder={bot.name}
            className="flex-1"
          />
          <Button variant="outline" onClick={handleSave}>
            {saved ? 'Saved ✓' : 'Rename'}
          </Button>
        </div>
        <p className="text-xs text-muted-foreground">
          Current: <strong>{bot.name}</strong> — URL: {bot.url}
        </p>
      </CardContent>
    </Card>
  );
}

export function SettingsView() {
  const {
    theme, setTheme,
    timezone, setTimezone,
    autoRefresh, setAutoRefresh,
    refreshInterval, setRefreshInterval,
    notifications, setNotifications,
    notifyEntry, setNotifyEntry,
    notifyExit, setNotifyExit,
    notifyCancel, setNotifyCancel,
    profitColor, setProfitColor,
    lossColor, setLossColor,
    heikinAshi, setHeikinAshi,
    candleCount, setCandleCount,
    reducedPairCalls, setReducedPairCalls,
    chartScaleSide, setChartScaleSide,
    confirmTradeExit, setConfirmTradeExit,
    openTradesInTitle, setOpenTradesInTitle,
    backgroundSync, setBackgroundSync,
    multiPaneButtonsShowText, setMultiPaneButtonsShowText,
    backtestAdditionalMetrics, setBacktestAdditionalMetrics,
    resetSettings,
  } = useSettingsStore();

  const { colorPreference, colorUp, colorDown, setColorPreference } = useColorStore();

  const { resetDashboardLayout, resetTradingLayout } = useLayoutStore();

  return (
    <div className="space-y-6 max-w-2xl">
      <div>
        <h1 className="text-2xl font-bold">Settings</h1>
        <p className="text-muted-foreground">Customize your dashboard preferences</p>
      </div>

      {/* Bot Rename */}
      <BotRenameSection />

      {/* UI Settings */}
      <Card>
        <CardHeader>
          <CardTitle>UI Settings</CardTitle>
          <CardDescription>Appearance and display preferences</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <div className="space-y-2">
            <Label>Theme</Label>
            <Select value={theme} onValueChange={setTheme}>
              <SelectTrigger><SelectValue /></SelectTrigger>
              <SelectContent>
                <SelectItem value="light">☀️ Light</SelectItem>
                <SelectItem value="dark">🌙 Dark</SelectItem>
                <SelectItem value="system">🖥️ System</SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div className="space-y-2">
            <Label>Timezone</Label>
            <Select value={timezone} onValueChange={setTimezone}>
              <SelectTrigger><SelectValue /></SelectTrigger>
              <SelectContent>
                {timezones.map((tz) => (
                  <SelectItem key={tz} value={tz}>{tz}</SelectItem>
                ))}
              </SelectContent>
            </Select>
          </div>

          <div className="space-y-2">
            <Label>Open Trades in Title</Label>
            <Select value={openTradesInTitle} onValueChange={setOpenTradesInTitle}>
              <SelectTrigger><SelectValue /></SelectTrigger>
              <SelectContent>
                <SelectItem value="none">None</SelectItem>
                <SelectItem value="asTitle">As Title</SelectItem>
                <SelectItem value="showPill">Show Pill</SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div className="grid grid-cols-2 gap-4">
            <div className="space-y-2">
              <Label htmlFor="profit-color">Profit Color</Label>
              <div className="flex items-center gap-2">
                <Input id="profit-color" type="color" value={profitColor}
                  onChange={(e) => setProfitColor(e.target.value)} className="w-12 h-10 p-1" />
                <span className="text-sm text-muted-foreground">{profitColor}</span>
              </div>
            </div>
            <div className="space-y-2">
              <Label htmlFor="loss-color">Loss Color</Label>
              <div className="flex items-center gap-2">
                <Input id="loss-color" type="color" value={lossColor}
                  onChange={(e) => setLossColor(e.target.value)} className="w-12 h-10 p-1" />
                <span className="text-sm text-muted-foreground">{lossColor}</span>
              </div>
            </div>
          </div>
        </CardContent>
      </Card>

      {/* Chart Settings */}
      <Card>
        <CardHeader>
          <CardTitle>Chart Settings</CardTitle>
          <CardDescription>Configure chart display options</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <SettingRow label="Heikin Ashi" description="Use Heikin Ashi candles instead of standard OHLC">
            <Switch checked={heikinAshi} onCheckedChange={setHeikinAshi} />
          </SettingRow>

          <SettingRow label="Reduced Pair Calls" description="Reduce API calls when switching pairs">
            <Switch checked={reducedPairCalls} onCheckedChange={setReducedPairCalls} />
          </SettingRow>

          <div className="space-y-2">
            <Label>Y-Axis Side</Label>
            <div className="flex gap-2">
              {['left', 'right'].map((side) => (
                <Button
                  key={side}
                  size="sm"
                  variant={chartScaleSide === side ? 'default' : 'outline'}
                  onClick={() => setChartScaleSide(side)}
                  className="flex-1 capitalize"
                >
                  {side}
                </Button>
              ))}
            </div>
          </div>

          <div className="space-y-2">
            <Label>Default Candle Count</Label>
            <Input
              type="number"
              min="50"
              max="5000"
              step="50"
              value={candleCount}
              onChange={(e) => setCandleCount(parseInt(e.target.value) || 500)}
            />
          </div>
        </CardContent>
      </Card>

      {/* Data Refresh */}
      <Card>
        <CardHeader>
          <CardTitle>Data Refresh</CardTitle>
          <CardDescription>Configure automatic data updates</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <SettingRow label="Auto Refresh" description="Automatically poll bot data">
            <Switch checked={autoRefresh} onCheckedChange={setAutoRefresh} />
          </SettingRow>
          {autoRefresh && (
            <div className="space-y-2">
              <Label>Refresh Interval (seconds)</Label>
              <Input type="number" min="10" max="300" value={refreshInterval}
                onChange={(e) => setRefreshInterval(parseInt(e.target.value))} />
            </div>
          )}
        </CardContent>
      </Card>

      {/* Notifications */}
      <Card>
        <CardHeader>
          <CardTitle>Notifications</CardTitle>
          <CardDescription>Browser notification settings via WebSocket</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <SettingRow label="Enable Notifications" description="Show browser notifications for trade events">
            <Switch checked={notifications} onCheckedChange={setNotifications} />
          </SettingRow>
          {notifications && (
            <>
              <SettingRow label="Entry Notifications" description="Notify on trade entry / fill">
                <Switch checked={notifyEntry} onCheckedChange={setNotifyEntry} />
              </SettingRow>
              <SettingRow label="Exit Notifications" description="Notify on trade exit / fill">
                <Switch checked={notifyExit} onCheckedChange={setNotifyExit} />
              </SettingRow>
              <SettingRow label="Cancel Notifications" description="Notify on order cancellations">
                <Switch checked={notifyCancel} onCheckedChange={setNotifyCancel} />
              </SettingRow>
            </>
          )}
        </CardContent>
      </Card>

      {/* Confirm Dialogs */}
      <Card>
        <CardHeader>
          <CardTitle>Confirm Dialogs</CardTitle>
          <CardDescription>Control when confirmation dialogs are shown</CardDescription>
        </CardHeader>
        <CardContent className="space-y-4">
          <SettingRow label="Confirm Trade Exit" description="Ask for confirmation before force-exiting a trade">
            <Switch checked={confirmTradeExit} onCheckedChange={setConfirmTradeExit} />
          </SettingRow>
          <SettingRow label="Background Sync" description="Keep background sync running while other bots are selected">
            <Switch checked={backgroundSync} onCheckedChange={setBackgroundSync} />
          </SettingRow>
          <SettingRow label="Show Text on Multi Pane Buttons" description="Show text on multi pane buttons. If disabled, only shows icons.">
            <Switch checked={multiPaneButtonsShowText} onCheckedChange={setMultiPaneButtonsShowText} />
          </SettingRow>
        </CardContent>
      </Card>

      {/* Candle Color Preference */}
      <Card>
        <CardHeader>
          <CardTitle>Candle Color Preference</CardTitle>
          <CardDescription>Choose candle color convention for charts</CardDescription>
        </CardHeader>
        <CardContent className="space-y-3">
          <div className="flex flex-col gap-2">
            {[
              { value: ColorPreferences.GREEN_UP, label: 'Green Up / Red Down' },
              { value: ColorPreferences.RED_UP, label: 'Green Down / Red Up' },
            ].map((opt) => (
              <label key={opt.value} className="flex items-center gap-2 cursor-pointer">
                <input
                  type="radio"
                  name="colorPref"
                  value={opt.value}
                  checked={colorPreference === opt.value}
                  onChange={() => setColorPreference(opt.value)}
                  className="accent-primary"
                />
                <span className="text-sm">{opt.label}</span>
                <span className="ml-2 flex items-center gap-1 text-xs">
                  <span className="inline-block w-3 h-3 rounded-sm" style={{ background: opt.value === ColorPreferences.GREEN_UP ? '#26A69A' : '#ef5350' }} />
                  ↑
                  <span className="inline-block w-3 h-3 rounded-sm" style={{ background: opt.value === ColorPreferences.GREEN_UP ? '#ef5350' : '#26A69A' }} />
                  ↓
                </span>
              </label>
            ))}
          </div>
        </CardContent>
      </Card>

      {/* Backtesting Metrics */}
      <Card>
        <CardHeader>
          <CardTitle>Backtesting Settings</CardTitle>
          <CardDescription>Select which extra metrics are shown per-pair / per-tag in backtest results</CardDescription>
        </CardHeader>
        <CardContent>
          <div className="flex flex-wrap gap-2">
            {availableBacktestMetrics.map((m) => {
              const checked = (backtestAdditionalMetrics ?? []).includes(m.field);
              return (
                <label key={m.field} className="flex items-center gap-1.5 cursor-pointer border rounded px-2 py-1 text-xs hover:bg-accent">
                  <input
                    type="checkbox"
                    checked={checked}
                    onChange={() => {
                      const next = checked
                        ? (backtestAdditionalMetrics ?? []).filter((f) => f !== m.field)
                        : [...(backtestAdditionalMetrics ?? []), m.field];
                      setBacktestAdditionalMetrics(next);
                    }}
                    className="accent-primary"
                  />
                  {m.header}
                </label>
              );
            })}
          </div>
          <p className="text-xs text-muted-foreground mt-2">Shown in per-pair / per-tag breakdown tables.</p>
        </CardContent>
      </Card>

      {/* Layout */}
      <Card>
        <CardHeader>
          <CardTitle>Layout</CardTitle>
          <CardDescription>Reset layout configurations</CardDescription>
        </CardHeader>
        <CardContent className="space-y-2">
          <Button variant="outline" onClick={resetDashboardLayout} className="w-full">
            Reset Dashboard Layout
          </Button>
          <Button variant="outline" onClick={resetTradingLayout} className="w-full">
            Reset Trading Layout
          </Button>
        </CardContent>
      </Card>

      {/* Danger Zone */}
      <Card>
        <CardHeader>
          <CardTitle>Danger Zone</CardTitle>
        </CardHeader>
        <CardContent>
          <Button variant="destructive" onClick={resetSettings} className="w-full">
            Reset All Settings to Defaults
          </Button>
        </CardContent>
      </Card>
    </div>
  );
}

import { useEffect, useRef, useCallback } from 'react';
import { useBotStore } from '@/stores/botStore';
import { useSettingsStore } from '@/stores/settingsStore';
import { useAlertsStore } from '@/stores/alertsStore';

const MSG_TYPES = {
  ENTRY: 'entry',
  ENTRY_FILL: 'entry_fill',
  ENTRY_CANCEL: 'entry_cancel',
  EXIT: 'exit',
  EXIT_FILL: 'exit_fill',
  EXIT_CANCEL: 'exit_cancel',
};

function showBrowserNotification(title, body) {
  if (!('Notification' in window)) return;
  if (Notification.permission === 'granted') {
    new Notification(title, { body, icon: '/favicon.ico' });
  } else if (Notification.permission !== 'denied') {
    Notification.requestPermission().then((perm) => {
      if (perm === 'granted') new Notification(title, { body });
    });
  }
}

/**
 * Connects to freqtrade WebSocket API for a single bot.
 * Handles trade entry/exit/cancel events.
 */
export function useFreqtradeWS(botId) {
  const { bots, fetchOpenTrades, fetchClosedTrades, fetchProfit } = useBotStore();
  const { notifications, notifyEntry, notifyExit, notifyCancel } = useSettingsStore();
  const wsRef = useRef(null);
  const reconnectRef = useRef(null);
  const mountedRef = useRef(true);

  const connect = useCallback(() => {
    const bot = useBotStore.getState().bots[botId];
    if (!bot || !bot.isOnline) return;

    try {
      const url = bot.url.replace(/^https?/, (m) => (m === 'https' ? 'wss' : 'ws'));
      const token = btoa(`${bot.username}:${bot.password}`);
      const wsUrl = `${url}/api/v1/message/ws?token=${token}`;

      const ws = new WebSocket(wsUrl);
      wsRef.current = ws;

      ws.onopen = () => {
        console.log(`[WS] Connected to ${bot.name}`);
        // Subscribe to trade messages
        ws.send(JSON.stringify({ type: 'subscribe', data: Object.values(MSG_TYPES) }));
      };

      ws.onmessage = (event) => {
        try {
          const msg = JSON.parse(event.data);
          handleMessage(msg, bot);
        } catch (e) {
          console.warn('[WS] Parse error:', e);
        }
      };

      ws.onclose = (e) => {
        console.log(`[WS] Disconnected from ${bot.name} (${e.code})`);
        if (mountedRef.current) {
          // Reconnect after 5s
          reconnectRef.current = setTimeout(connect, 5000);
        }
      };

      ws.onerror = (e) => {
        console.warn('[WS] Error:', e);
      };
    } catch (e) {
      console.warn('[WS] Connection failed:', e);
      reconnectRef.current = setTimeout(connect, 5000);
    }
  }, [botId]);

  const handleMessage = useCallback((msg, bot) => {
    const { type, data } = msg;
    if (!type || !data) return;

    const { notifications: notifEnabled, notifyEntry, notifyExit, notifyCancel } = useSettingsStore.getState();
    const { addAlert } = useAlertsStore.getState();

    let title = '';
    let body = '';
    let shouldNotify = false;
    let alertSeverity = 'info';

    switch (type) {
      case MSG_TYPES.ENTRY:
      case MSG_TYPES.ENTRY_FILL:
        title = `${bot.name}: Entry fill`;
        body = `${data.pair} ${data.direction ?? ''} @ ${data.open_rate ?? data.current_rate}${data.enter_tag ? ' — ' + data.enter_tag : ''}`;
        shouldNotify = notifyEntry;
        alertSeverity = 'success';
        fetchOpenTrades(botId);
        break;

      case MSG_TYPES.ENTRY_CANCEL:
        title = `${bot.name}: Entry cancelled`;
        body = `${data.pair} — ${data.reason || ''}`;
        shouldNotify = notifyCancel;
        alertSeverity = 'warning';
        fetchOpenTrades(botId);
        break;

      case MSG_TYPES.EXIT:
      case MSG_TYPES.EXIT_FILL: {
        const pct = data.profit_ratio != null
          ? ` (${(data.profit_ratio * 100).toFixed(2)}%)`
          : '';
        title = `${bot.name}: Exit fill`;
        body = `${data.pair}${pct} — ${data.exit_reason || ''}`;
        shouldNotify = notifyExit;
        alertSeverity = 'success';
        fetchOpenTrades(botId);
        fetchClosedTrades(botId);
        fetchProfit(botId);
        break;
      }

      case MSG_TYPES.EXIT_CANCEL:
        title = `${bot.name}: Exit cancelled`;
        body = `${data.pair} — ${data.reason || ''}`;
        shouldNotify = notifyCancel;
        alertSeverity = 'warning';
        fetchOpenTrades(botId);
        break;

      default:
        break;
    }

    if (title && notifEnabled && shouldNotify) {
      showBrowserNotification(title, body);
      addAlert({ title, message: body, severity: alertSeverity, timeout: 6000 });
    }
  }, [botId]);

  useEffect(() => {
    mountedRef.current = true;
    connect();
    return () => {
      mountedRef.current = false;
      clearTimeout(reconnectRef.current);
      if (wsRef.current) {
        wsRef.current.onclose = null; // prevent reconnect on unmount
        wsRef.current.close();
      }
    };
  }, [botId, connect]);
}

/**
 * Connects WebSocket for all active bots.
 */
export function useAllBotsWS() {
  const { bots } = useBotStore();
  const botIds = Object.keys(bots);
  // Individual hooks per bot managed below
  return botIds;
}

import { Outlet } from 'react-router-dom';
import { NavBar } from './NavBar';
import { NavFooter } from './NavFooter';
import { useAutoRefresh } from '@/hooks/useAutoRefresh';
import { useFreqtradeWS } from '@/hooks/useFreqtradeWS';
import { useBotStore } from '@/stores/botStore';

function BotWSConnector({ botId }) {
  useFreqtradeWS(botId);
  return null;
}

function AppServices() {
  useAutoRefresh();
  const bots = useBotStore((s) => s.bots);
  const botIds = Object.keys(bots);
  return (
    <>
      {botIds.map((id) => (
        <BotWSConnector key={id} botId={id} />
      ))}
    </>
  );
}

export function AppLayout() {
  return (
    <div className="flex flex-col h-screen bg-background">
      <AppServices />
      <NavBar />
      <main className="flex-1 overflow-auto p-4">
        <Outlet />
      </main>
      <NavFooter />
    </div>
  );
}

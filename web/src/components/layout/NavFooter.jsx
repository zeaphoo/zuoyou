import { useBotStore } from '@/stores/botStore';
import { Badge } from '@/components/ui/badge';

export function NavFooter() {
  const { botCount, onlineBotCount, activeBot } = useBotStore();

  return (
    <footer className="border-t bg-background px-4 py-2">
      <div className="flex items-center justify-between text-xs text-muted-foreground">
        <div className="flex items-center gap-4">
          <span>Zuoyou UI v0.1.0</span>
          {botCount > 0 && (
            <div className="flex items-center gap-2">
              <span>Bots:</span>
              <Badge variant="outline" className="text-xs">
                {onlineBotCount}/{botCount} Online
              </Badge>
            </div>
          )}
        </div>
        <div className="flex items-center gap-4">
          {activeBot && (
            <div className="flex items-center gap-2">
              <span>Active:</span>
              <span className="font-medium">{activeBot.name}</span>
              <Badge 
                variant={activeBot.isOnline ? 'success' : 'destructive'}
                className="text-xs"
              >
                {activeBot.isOnline ? 'Online' : 'Offline'}
              </Badge>
            </div>
          )}
          <a 
            href="https://github.com/freqtrade/freqtrade" 
            target="_blank" 
            rel="noopener noreferrer"
            className="hover:text-foreground transition-colors"
          >
            Powered by Freqtrade
          </a>
        </div>
      </div>
    </footer>
  );
}

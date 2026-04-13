import { useState } from 'react';
import { useNavigate, useSearchParams } from 'react-router-dom';
import { Bot, Plus, Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { useBotStore } from '@/stores/botStore';

export function LoginView() {
  const navigate = useNavigate();
  const [searchParams] = useSearchParams();
  const redirect = searchParams.get('redirect') || '/dashboard';
  
  const { bots, addBot, removeBot, selectBot, hasBots } = useBotStore();
  
  const [formData, setFormData] = useState({
    name: '',
    url: 'http://localhost:8080',
    username: '',
    password: '',
  });
  const [isConnecting, setIsConnecting] = useState(false);
  const [error, setError] = useState('');

  const handleSubmit = async (e) => {
    e.preventDefault();
    setIsConnecting(true);
    setError('');

    try {
      // Create bot ID from name or generate one
      const botId = `bot-${Date.now()}`;
      
      // Add bot to store
      addBot({
        id: botId,
        name: formData.name || formData.url,
        url: formData.url,
        username: formData.username,
        password: formData.password,
      });

      // Try to ping the bot
      const { pingBot } = useBotStore.getState();
      const isOnline = await pingBot(botId);
      
      if (isOnline) {
        selectBot(botId);
        navigate(redirect);
      } else {
        setError('Could not connect to bot. Please check your credentials and URL.');
      }
    } catch (err) {
      setError(err.message || 'Connection failed');
    } finally {
      setIsConnecting(false);
    }
  };

  const handleConnectExisting = async (botId) => {
    setIsConnecting(true);
    try {
      const { pingBot, selectBot } = useBotStore.getState();
      const isOnline = await pingBot(botId);
      
      if (isOnline) {
        selectBot(botId);
        navigate(redirect);
      } else {
        setError('Bot is offline. Please check if the bot is running.');
      }
    } catch (err) {
      setError(err.message);
    } finally {
      setIsConnecting(false);
    }
  };

  return (
    <div className="flex items-center justify-center min-h-[calc(100vh-8rem)]">
      <div className="w-full max-w-md space-y-4">
        {/* Existing Bots */}
        {hasBots && (
          <Card>
            <CardHeader>
              <CardTitle className="flex items-center gap-2">
                <Bot className="h-5 w-5" />
                Existing Bots
              </CardTitle>
              <CardDescription>
                Click on a bot to connect
              </CardDescription>
            </CardHeader>
            <CardContent className="space-y-2">
              {Object.values(bots).map((bot) => (
                <div
                  key={bot.id}
                  className="flex items-center justify-between p-3 border rounded-lg hover:bg-accent transition-colors"
                >
                  <div className="flex-1 min-w-0">
                    <p className="font-medium truncate">{bot.name}</p>
                    <p className="text-sm text-muted-foreground truncate">{bot.url}</p>
                  </div>
                  <div className="flex items-center gap-2">
                    <Button
                      size="sm"
                      onClick={() => handleConnectExisting(bot.id)}
                      disabled={isConnecting}
                    >
                      Connect
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon"
                      onClick={() => removeBot(bot.id)}
                    >
                      <Trash2 className="h-4 w-4 text-destructive" />
                    </Button>
                  </div>
                </div>
              ))}
            </CardContent>
          </Card>
        )}

        {/* Add New Bot */}
        <Card>
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <Plus className="h-5 w-5" />
              Add New Bot
            </CardTitle>
            <CardDescription>
              Enter your freqtrade bot credentials to connect
            </CardDescription>
          </CardHeader>
          <CardContent>
            <form onSubmit={handleSubmit} className="space-y-4">
              <div className="space-y-2">
                <Label htmlFor="name">Bot Name (optional)</Label>
                <Input
                  id="name"
                  placeholder="My Trading Bot"
                  value={formData.name}
                  onChange={(e) => setFormData({ ...formData, name: e.target.value })}
                />
              </div>

              <div className="space-y-2">
                <Label htmlFor="url">Bot URL</Label>
                <Input
                  id="url"
                  type="url"
                  placeholder="http://localhost:8080"
                  value={formData.url}
                  onChange={(e) => setFormData({ ...formData, url: e.target.value })}
                  required
                />
              </div>

              <div className="space-y-2">
                <Label htmlFor="username">Username</Label>
                <Input
                  id="username"
                  placeholder="freqtrader"
                  value={formData.username}
                  onChange={(e) => setFormData({ ...formData, username: e.target.value })}
                  required
                />
              </div>

              <div className="space-y-2">
                <Label htmlFor="password">Password</Label>
                <Input
                  id="password"
                  type="password"
                  placeholder="••••••••"
                  value={formData.password}
                  onChange={(e) => setFormData({ ...formData, password: e.target.value })}
                  required
                />
              </div>

              {error && (
                <div className="p-3 text-sm text-destructive bg-destructive/10 rounded-md">
                  {error}
                </div>
              )}

              <Button type="submit" className="w-full" disabled={isConnecting}>
                {isConnecting ? 'Connecting...' : 'Connect Bot'}
              </Button>
            </form>
          </CardContent>
        </Card>
      </div>
    </div>
  );
}

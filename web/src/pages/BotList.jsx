import { useEffect, useState, useCallback } from 'react';
import { Link } from 'react-router-dom';
import { useMgrStore } from '@/stores/mgrStore';
import { Card, CardHeader, CardTitle, CardContent } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Badge } from '@/components/ui/badge';
import { Loader2, Eye } from 'lucide-react';

function AgentList() {
  const agents = useMgrStore((s) => s.agents);
  const fetchAgents = useMgrStore((s) => s.fetchAgents);
  const createAgent = useMgrStore((s) => s.createAgent);
  const updateAgent = useMgrStore((s) => s.updateAgent);
  const deleteAgent = useMgrStore((s) => s.deleteAgent);

  const [loading, setLoading] = useState(true);
  const [error, setError] = useState(null);
  const [showModal, setShowModal] = useState(false);
  const [formData, setFormData] = useState({
    name: '',
    symbol: '',
    strategy: '',
    config: ''
  });

  const load = useCallback(async () => {
    try {
      setError(null);
      await fetchAgents();
    } catch (e) {
      setError(e.message);
    } finally {
      setLoading(false);
    }
  }, [fetchAgents]);

  useEffect(() => {
    load();
  }, [load]);

  const handleSubmit = async (e) => {
    e.preventDefault();
    await createAgent(formData);
    setShowModal(false);
    setFormData({ name: '', symbol: '', strategy: '', config: '' });
  };

  const handleStatusChange = async (id, newStatus) => {
    await updateAgent(id, { status: newStatus });
  };

  const handleDelete = async (id) => {
    if (confirm('Are you sure you want to delete this agent?')) {
      await deleteAgent(id);
    }
  };

  if (loading) {
    return (
      <div className="flex justify-center items-center h-64">
        <Loader2 className="h-8 w-8 animate-spin" />
      </div>
    );
  }

  if (error) {
    return (
      <div className="flex justify-center items-center h-64">
        <p className="text-destructive">{error}</p>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex justify-between items-center">
        <h1 className="text-3xl font-bold">Trading Agents</h1>
        <Button onClick={() => setShowModal(true)}>
          Create Agent
        </Button>
      </div>

      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
        {agents.map((agent) => (
          <Card key={agent.id}>
            <CardHeader>
              <div className="flex justify-between items-start">
                <CardTitle>{agent.name}</CardTitle>
                <Badge variant={
                  agent.status === 'running' ? 'default' :
                  agent.status === 'error' ? 'destructive' : 'secondary'
                }>
                  {agent.status}
                </Badge>
              </div>
            </CardHeader>
            <CardContent className="space-y-2">
              <p><span className="text-muted-foreground">Symbol:</span> {agent.symbol}</p>
              <p><span className="text-muted-foreground">Strategy:</span> {agent.strategy}</p>
              <p><span className="text-muted-foreground">Created:</span> {new Date(agent.created_at).toLocaleDateString()}</p>
              {agent.last_error && (
                <p className="text-red-600 text-sm">{agent.last_error}</p>
              )}

              <div className="flex flex-wrap gap-2 pt-4">
                <Link to={`/bot/${agent.id}`}>
                  <Button size="sm" variant="outline">
                    <Eye className="h-4 w-4 mr-1" />
                    View Details
                  </Button>
                </Link>
                {agent.status === 'stopped' && (
                  <Button
                    size="sm"
                    onClick={() => handleStatusChange(agent.id, 'running')}
                  >
                    Start
                  </Button>
                )}
                {agent.status === 'running' && (
                  <Button
                    size="sm"
                    variant="secondary"
                    onClick={() => handleStatusChange(agent.id, 'stopped')}
                  >
                    Stop
                  </Button>
                )}
                <Button
                  size="sm"
                  variant="destructive"
                  onClick={() => handleDelete(agent.id)}
                >
                  Delete
                </Button>
              </div>
            </CardContent>
          </Card>
        ))}
      </div>

      {/* Create Agent Modal */}
      {showModal && (
        <div className="fixed inset-0 z-50 flex items-center justify-center bg-black/50">
          <div className="bg-background rounded-lg border shadow-lg w-full max-w-md mx-4">
            <div className="p-6 space-y-4">
              <h3 className="text-lg font-semibold">Create New Agent</h3>
              <form onSubmit={handleSubmit} className="space-y-4">
                <div className="space-y-2">
                  <label className="text-sm font-medium">Name</label>
                  <input
                    type="text"
                    className="w-full px-3 py-2 border rounded-md bg-background"
                    value={formData.name}
                    onChange={(e) => setFormData({...formData, name: e.target.value})}
                    required
                  />
                </div>

                <div className="space-y-2">
                  <label className="text-sm font-medium">Symbol</label>
                  <input
                    type="text"
                    className="w-full px-3 py-2 border rounded-md bg-background"
                    placeholder="e.g., BTC/USDT"
                    value={formData.symbol}
                    onChange={(e) => setFormData({...formData, symbol: e.target.value})}
                    required
                  />
                </div>

                <div className="space-y-2">
                  <label className="text-sm font-medium">Strategy</label>
                  <input
                    type="text"
                    className="w-full px-3 py-2 border rounded-md bg-background"
                    placeholder="e.g., mean_reversion"
                    value={formData.strategy}
                    onChange={(e) => setFormData({...formData, strategy: e.target.value})}
                    required
                  />
                </div>

                <div className="space-y-2">
                  <label className="text-sm font-medium">Config (JSON, optional)</label>
                  <textarea
                    className="w-full px-3 py-2 border rounded-md bg-background h-24"
                    value={formData.config}
                    onChange={(e) => setFormData({...formData, config: e.target.value})}
                  />
                </div>

                <div className="flex justify-end gap-2 pt-4">
                  <Button type="button" variant="outline" onClick={() => setShowModal(false)}>
                    Cancel
                  </Button>
                  <Button type="submit">
                    Create
                  </Button>
                </div>
              </form>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

export default AgentList;

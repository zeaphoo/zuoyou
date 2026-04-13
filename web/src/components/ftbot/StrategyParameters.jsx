export function StrategyParameters({ strategy }) {
  const params = strategy?.params ?? [];

  if (params.length === 0) {
    return <div className="p-4 text-sm text-muted-foreground">This strategy has no parameters.</div>;
  }

  // Group by space
  const bySpace = {};
  params.forEach((p) => {
    if (!bySpace[p.space]) bySpace[p.space] = [];
    bySpace[p.space].push(p);
  });

  const sortedSpaces = Object.keys(bySpace).sort();

  return (
    <div className="text-start space-y-4">
      {sortedSpaces.map((space) => (
        <div key={space}>
          <h3 className="text-sm font-bold underline mb-2" title={`Space ${space}`}>{space}</h3>
          <div className="space-y-1">
            {bySpace[space]
              .slice()
              .sort((a, b) => a.name.localeCompare(b.name))
              .map((param) => (
                <div
                  key={param.name}
                  className="flex justify-between text-xs py-0.5 border-b border-border/30"
                  title={param.param_type}
                >
                  <span className="text-muted-foreground">{param.name}</span>
                  <span className="font-medium">{String(param.value)}</span>
                </div>
              ))}
          </div>
        </div>
      ))}
    </div>
  );
}

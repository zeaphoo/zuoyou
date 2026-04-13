export function ProfitSymbol({ profit }) {
  const isProfitable = profit == null ? null : profit > 0;

  const baseStyle = {
    width: 0,
    height: 0,
    borderStyle: 'solid',
    display: 'inline-block',
  };

  if (isProfitable === true) {
    return (
      <div style={{
        ...baseStyle,
        borderWidth: '0 0.45rem 0.7rem 0.45rem',
        borderColor: 'transparent transparent var(--color-profit, #22c55e) transparent',
      }} />
    );
  }
  if (isProfitable === false) {
    return (
      <div style={{
        ...baseStyle,
        borderWidth: '0.7rem 0.45rem 0 0.45rem',
        borderColor: 'var(--color-loss, #ef4444) transparent transparent transparent',
      }} />
    );
  }
  return (
    <div style={{
      ...baseStyle,
      borderWidth: '0.7rem 0.45rem 0 0.45rem',
      borderColor: 'transparent transparent transparent transparent',
    }} />
  );
}

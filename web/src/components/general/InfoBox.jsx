import { Info } from 'lucide-react';

export function InfoBox({ hint }) {
  return (
    <span title={hint} className="text-muted-foreground cursor-help inline-flex items-center">
      <Info className="h-3.5 w-3.5" />
    </span>
  );
}

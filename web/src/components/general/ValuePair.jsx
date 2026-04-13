import { Info } from 'lucide-react';
import { cn } from '@/lib/utils';

export function ValuePair({
  description,
  help = '',
  classLabel = 'w-4/12 font-bold',
  classValue = 'w-8/12',
  children,
}) {
  return (
    <div className="flex w-full">
      <div className={cn('flex justify-between items-center mr-2', classLabel)}>
        <label className="text-sm">{description}</label>
        {help && (
          <span title={help} className="ml-1 text-muted-foreground cursor-help">
            <Info className="h-3 w-3 inline" />
          </span>
        )}
      </div>
      <div className={cn('text-sm', classValue)}>{children}</div>
    </div>
  );
}

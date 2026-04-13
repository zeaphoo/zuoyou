import { Card, CardHeader, CardTitle, CardContent } from '@/components/ui/card';
import { GripHorizontal } from 'lucide-react';
import { cn } from '@/lib/utils';

export function DraggableContainer({ children, header, className, dragHandle = true }) {
  return (
    <Card className={cn('h-full flex flex-col', className)}>
      {header && (
        <CardHeader className="py-3 px-4 drag-header cursor-move">
          <CardTitle className="text-sm font-medium flex items-center justify-between">
            <span>{header}</span>
            {dragHandle && (
              <GripHorizontal className="h-4 w-4 text-muted-foreground" />
            )}
          </CardTitle>
        </CardHeader>
      )}
      <CardContent className={cn('flex-1 overflow-auto', !header && 'pt-4')}>
        {children}
      </CardContent>
    </Card>
  );
}

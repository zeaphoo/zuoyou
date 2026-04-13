import { useId } from 'react';
import { Switch } from '@/components/ui/switch';
import { Label } from '@/components/ui/label';

export function BaseCheckbox({ checked, onCheckedChange, disabled = false, children, hint, className }) {
  const id = useId();
  return (
    <div className={className}>
      <div className="flex items-center gap-2">
        <Switch
          id={id}
          checked={checked}
          onCheckedChange={onCheckedChange}
          disabled={disabled}
          className="scale-75"
        />
        <Label htmlFor={id} className="text-sm cursor-pointer select-none">
          {children}
        </Label>
      </div>
      {hint && (
        <p className="text-sm text-muted-foreground mt-0.5 ml-9">{hint}</p>
      )}
    </div>
  );
}

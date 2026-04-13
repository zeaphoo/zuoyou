import { Plus, Trash2 } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

export function BaseStringList({ value = [], onChange, placeholder = '' }) {
  const update = (idx, val) => {
    const next = [...value];
    next[idx] = val;
    onChange?.(next);
  };
  const remove = (idx) => onChange?.(value.filter((_, i) => i !== idx));
  const add = () => onChange?.([...value, '']);

  return (
    <div className="flex flex-row gap-2">
      <div className="flex gap-1 flex-col w-full">
        {value.map((val, idx) => (
          <div key={idx} className="flex flex-row gap-1">
            <Input
              value={val}
              placeholder={placeholder}
              className="h-7 text-xs"
              onChange={(e) => update(idx, e.target.value)}
            />
            <Button
              size="icon"
              variant="outline"
              className="h-7 w-7 shrink-0"
              title="Delete"
              onClick={() => remove(idx)}
            >
              <Trash2 className="h-3 w-3" />
            </Button>
          </div>
        ))}
      </div>
      <Button
        size="icon"
        variant="outline"
        className="h-7 w-7 shrink-0 mt-auto"
        title="Add new value"
        onClick={add}
      >
        <Plus className="h-3 w-3" />
      </Button>
    </div>
  );
}

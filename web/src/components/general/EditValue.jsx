import { useState, useEffect } from 'react';
import { Pencil, Copy, Trash2, Plus, Check, X } from 'lucide-react';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';

const Mode = { None: 0, Editing: 1, Adding: 2, Duplicating: 3 };

export function EditValue({
  value = '',
  editableName = 'item',
  allowEdit = false,
  allowAdd = false,
  allowDuplicate = false,
  alignVertical = false,
  onDelete,
  onNew,
  onDuplicate,
  onRename,
  children,
}) {
  const [mode, setMode] = useState(Mode.None);
  const [localName, setLocalName] = useState(value);

  useEffect(() => { setLocalName(value); }, [value]);

  function abort() { setMode(Mode.None); setLocalName(value); }

  function duplicate() { setLocalName(localName + ' (copy)'); setMode(Mode.Duplicating); }

  function addNew() { setLocalName(''); setMode(Mode.Adding); }

  function save() {
    if (mode === Mode.Adding) onNew?.(localName);
    else if (mode === Mode.Duplicating) onDuplicate?.(value, localName);
    else onRename?.(value, localName);
    setMode(Mode.None);
  }

  const btnRow = `flex gap-1 ms-1 ${alignVertical ? 'flex-col' : 'flex-row'}`;

  return (
    <form className="flex flex-row" onSubmit={(e) => { e.preventDefault(); save(); }}>
      <div className="grow min-w-0">
        {mode === Mode.None ? children : (
          <Input
            value={localName}
            className="h-7 text-xs"
            onChange={(e) => setLocalName(e.target.value)}
            autoFocus
          />
        )}
      </div>
      <div className={btnRow}>
        {allowEdit && mode === Mode.None && (
          <>
            <Button size="icon" variant="ghost" className="h-6 w-6" title={`Edit ${editableName}`} onClick={() => setMode(Mode.Editing)}>
              <Pencil className="h-3 w-3" />
            </Button>
            {allowDuplicate && (
              <Button size="icon" variant="ghost" className="h-6 w-6" title={`Duplicate ${editableName}`} onClick={duplicate}>
                <Copy className="h-3 w-3" />
              </Button>
            )}
            <Button size="icon" variant="ghost" className="h-6 w-6 text-destructive hover:text-destructive" title={`Delete ${editableName}`} onClick={() => onDelete?.(value)}>
              <Trash2 className="h-3 w-3" />
            </Button>
          </>
        )}
        {allowAdd && mode === Mode.None && (
          <Button size="icon" variant="ghost" className="h-6 w-6" title={`Add new ${editableName}`} onClick={addNew}>
            <Plus className="h-3 w-3" />
          </Button>
        )}
        {mode !== Mode.None && (
          <>
            <Button size="icon" variant="ghost" className="h-6 w-6 text-green-500" title="Save" type="submit">
              <Check className="h-3 w-3" />
            </Button>
            <Button size="icon" variant="ghost" className="h-6 w-6" title="Cancel" type="button" onClick={abort}>
              <X className="h-3 w-3" />
            </Button>
          </>
        )}
      </div>
    </form>
  );
}

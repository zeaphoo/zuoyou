import { useState } from 'react';
import { Copy, Check } from 'lucide-react';
import { cn } from '@/lib/utils';

/**
 * Code block with a hover copy-to-clipboard button.
 * Props:
 *   content  – string or object (will be JSON.stringify'd)
 *   isValid  – boolean (true = show copy icon)
 */
export function CopyableTextfield({ content, isValid = true }) {
  const [copied, setCopied] = useState(false);

  const text = typeof content === 'string' ? content : JSON.stringify(content, null, 2);

  const handleCopy = () => {
    if (!navigator.clipboard) return;
    navigator.clipboard.writeText(text).then(() => {
      setCopied(true);
      setTimeout(() => setCopied(false), 1500);
    });
  };

  return (
    <div className="relative group">
      {isValid && (
        <button
          className={cn(
            'absolute right-2 top-2 flex items-center gap-1 px-1.5 py-0.5 rounded text-xs',
            'bg-muted border border-border opacity-0 group-hover:opacity-100 transition-opacity',
            'hover:bg-accent cursor-pointer',
          )}
          onClick={handleCopy}
          title="Copy to clipboard"
        >
          {copied ? (
            <>
              <Check className="h-3 w-3 text-green-500" />
              <span>Copied!</span>
            </>
          ) : (
            <Copy className="h-3 w-3" />
          )}
        </button>
      )}
      <pre className="text-xs border border-border rounded bg-muted/50 p-3 m-0 overflow-auto text-left whitespace-pre-wrap break-all">
        <code>{text}</code>
      </pre>
    </div>
  );
}

import { Check, Copy } from 'lucide-react';
import { useState } from 'react';
import { t } from '@locales/index';
import { Button } from './Button';

export function CopyButton({ text, label, kind = 'plain' }: { text: string; label: string; kind?: 'main' | 'plain' | 'quiet' }) {
  const [done, setDone] = useState(false);
  const copy = async () => {
    await navigator.clipboard.writeText(text);
    setDone(true);
    setTimeout(() => setDone(false), 2000);
  };
  return (
    <Button kind={kind} onClick={() => void copy()}>
      {done ? <Check className="size-4" aria-hidden /> : <Copy className="size-4" aria-hidden />}
      <span aria-live="polite">{done ? t.creation.copied : label}</span>
    </Button>
  );
}

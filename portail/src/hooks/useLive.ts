import { createContext, useContext } from 'react';
import type { Load } from '@services/api/types/Load';
import type { QueueState } from '@services/api/types/QueueState';

export interface Live {
  /** False while the program does not answer. */
  open: boolean | undefined;
  load: Load | undefined;
  queue: QueueState | undefined;
  /** Grows when a render ends: the lists of films read themselves again. */
  ended: number;
  setQueue: (q: QueueState) => void;
}

export const LiveContext = createContext<Live>({ open: undefined, load: undefined, queue: undefined, ended: 0, setQueue: () => {} });
export const useLive = () => useContext(LiveContext);

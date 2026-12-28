import { createContext, useContext } from 'react';
import type { Activity } from '@services/api/types/Activity';
import type { ChangePreferences } from '@services/api/types/ChangePreferences';
import type { Load } from '@services/api/types/Load';
import type { Preferences } from '@services/api/types/Preferences';
import type { QueueState } from '@services/api/types/QueueState';

export interface Live {
  /** False while the program does not answer. */
  open: boolean | undefined;
  load: Load | undefined;
  queue: QueueState | undefined;
  /** What the AI did, the newest first. */
  activity: Activity[];
  preferences: Preferences | undefined;
  /** Grows when a render ends or a project is written: the lists read themselves again. */
  ended: number;
  /** Grows when a person or the AI says something of a video. */
  remarked: number;
  setQueue: (q: QueueState) => void;
  prefer: (ask: Partial<ChangePreferences>) => Promise<void>;
}

export const LiveContext = createContext<Live>({ open: undefined, load: undefined, queue: undefined, activity: [], preferences: undefined, ended: 0, remarked: 0, setQueue: () => {}, prefer: async () => {} });
export const useLive = () => useContext(LiveContext);

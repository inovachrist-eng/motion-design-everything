export interface Voice {
  id: string;
  name: string;
  lang: string;
  gender: string;
  provider: string;
  mode: 'local' | 'external';
}

export interface SpeechAsk {
  text: string;
  lang: string;
  voice: string;
  rate: string;
  mode: Voice['mode'];
  provider: string;
}

export interface Speech {
  id: string;
  filename: string;
  url: string;
  size_bytes: number;
  provider: string;
  voice: string;
}

import { defineConfig } from 'vitest/config';

// The first test of a file reads the big libraries: more than 5 s on a slow disk, without anything being wrong.
export default defineConfig({ test: { testTimeout: 30_000 } });

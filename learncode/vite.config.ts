import { defineConfig } from 'vite';
import react from '@vitejs/plugin-react';

// base './' => funktioniert auf GitHub Pages in einem Unterordner und beim lokalen Öffnen.
export default defineConfig({
  base: './',
  plugins: [react()],
  build: { chunkSizeWarningLimit: 1200 },
});

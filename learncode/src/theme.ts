import { useState } from 'react';

export type Theme = 'light' | 'dark';

export function useTheme(): [Theme, () => void] {
  const [theme, setTheme] = useState<Theme>(() => (document.documentElement.dataset.theme === 'dark' ? 'dark' : 'light'));
  const wechsle = () => {
    const neu: Theme = theme === 'dark' ? 'light' : 'dark';
    document.documentElement.dataset.theme = neu;
    try {
      localStorage.setItem('learncode.theme', neu);
    } catch {
      /* egal */
    }
    setTheme(neu);
  };
  return [theme, wechsle];
}

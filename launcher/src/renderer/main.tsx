import React from 'react';
import { createRoot } from 'react-dom/client';
import './styles.css';
import { App } from './App';
import { ToastProvider, TaskProvider } from './ui';

createRoot(document.getElementById('root')!).render(
	<React.StrictMode>
		<ToastProvider><TaskProvider><App /></TaskProvider></ToastProvider>
	</React.StrictMode>,
);

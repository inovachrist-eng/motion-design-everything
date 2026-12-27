import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { RouterProvider } from 'react-router-dom';
import { LiveProvider } from '@app/LiveProvider';
import { router } from '@app/routes';
import './index.css';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <LiveProvider>
      <RouterProvider router={router} />
    </LiveProvider>
  </StrictMode>,
);

import { createBrowserRouter } from 'react-router-dom';
import { NavigationShell } from '@features/navigation/components/NavigationShell';
import Films from '@pages/Films';
import Home from '@pages/Home';
import NotFound from '@pages/NotFound';

type Page = { default: React.ComponentType };
/** Read when it is opened: the first page stays light. */
const later = (load: () => Promise<Page>) => async () => ({ Component: (await load()).default });

export const router = createBrowserRouter([
  {
    element: <NavigationShell />,
    HydrateFallback: () => null,
    children: [
      { path: '/', element: <Home /> },
      { path: '/films', element: <Films /> },
      { path: '/films/:id', lazy: later(() => import('@pages/FilmDetail')) },
      { path: '/rendus', lazy: later(() => import('@pages/Renders')) },
      { path: '/rendus/:id', lazy: later(() => import('@pages/RenderDetail')) },
      { path: '/connexion', lazy: later(() => import('@pages/Connection')) },
      { path: '/voix', lazy: later(() => import('@pages/Voice')) },
      { path: '/atelier', lazy: later(() => import('@pages/Atelier')) },
      { path: '/bibliotheque', lazy: later(() => import('@pages/Library')) },
      { path: '/reglages', lazy: later(() => import('@pages/Settings')) },
      { path: '*', element: <NotFound /> },
    ],
  },
]);

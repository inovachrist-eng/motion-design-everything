import { createBrowserRouter, redirect } from 'react-router-dom';
import { NavigationShell } from '@features/navigation/components/NavigationShell';
import { api } from '@services/api/client';
import Home from '@pages/Home';
import NotFound from '@pages/NotFound';

type Page = { default: React.ComponentType };
/** Read when it is opened: the first page stays light. */
const later = (load: () => Promise<Page>) => async () => ({ Component: (await load()).default });
const home = () => redirect('/');

export const router = createBrowserRouter([
  {
    element: <NavigationShell />,
    HydrateFallback: () => null,
    children: [
      { path: '/', element: <Home /> },
      { path: '/creations/:id', lazy: later(() => import('@pages/Creation')) },
      { path: '/connexion', lazy: later(() => import('@pages/Connection')) },
      { path: '/voix', lazy: later(() => import('@pages/Voice')) },
      { path: '/atelier', lazy: later(() => import('@pages/Atelier')) },
      { path: '/bibliotheque', lazy: later(() => import('@pages/Library')) },
      { path: '/reglages', lazy: later(() => import('@pages/Settings')) },
      // Former addresses, kept in bookmarks and in the answers of an AI.
      { path: '/creations', loader: home },
      { path: '/films', loader: home },
      { path: '/films/:id', loader: ({ params, request }) => redirect(`/creations/${params.id}${new URL(request.url).search}`) },
      { path: '/rendus', loader: home },
      { path: '/rendus/:id', loader: async ({ params }) => redirect(await api.render(params.id ?? '').then((d) => `/creations/${d.render.film_id}`, () => '/')) },
      { path: '*', element: <NotFound /> },
    ],
  },
]);

import { Route, Routes, useLocation } from 'react-router-dom';
import { AnimatePresence, motion } from 'motion/react';
import { Layout } from './components/Layout';
import { HomePage } from './pages/HomePage';
import { StudioPage } from './pages/StudioPage';
import { VoicePage } from './pages/VoicePage';
import { AgentsPage } from './pages/AgentsPage';
import { MotionDocsPage } from './pages/MotionDocsPage';

function PageTransition({ children }: { children: React.ReactNode }) {
  return (
    <motion.div
      initial={{ opacity: 0, y: 8 }}
      animate={{ opacity: 1, y: 0 }}
      exit={{ opacity: 0, y: -6 }}
      transition={{ duration: 0.18 }}
    >
      {children}
    </motion.div>
  );
}

export default function App() {
  const location = useLocation();

  return (
    <AnimatePresence mode="wait">
      <Routes location={location} key={location.pathname}>
        <Route element={<Layout />}>
          <Route path="/" element={<PageTransition><HomePage /></PageTransition>} />
          <Route path="/studio" element={<PageTransition><StudioPage /></PageTransition>} />
          <Route path="/voice" element={<PageTransition><VoicePage /></PageTransition>} />
          <Route path="/agents" element={<PageTransition><AgentsPage /></PageTransition>} />
          <Route path="/docs" element={<PageTransition><MotionDocsPage /></PageTransition>} />
        </Route>
      </Routes>
    </AnimatePresence>
  );
}

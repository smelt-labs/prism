import React, { useEffect, useState } from 'react';
import { BrowserRouter, Navigate, Route, Routes } from 'react-router-dom';
import { apiFetch, clearToken, getToken } from './api';
import { AuthPage } from './pages/AuthPage';
import { DashboardPage } from './pages/DashboardPage';
import { PublicSharePage } from './pages/PublicSharePage';
import { SettingsPage } from './pages/SettingsPage';
import { WebsiteDetailPage } from './pages/WebsiteDetailPage';

export const App: React.FC = () => {
  const [loading, setLoading] = useState(true);
  const [needSetup, setNeedSetup] = useState(false);
  const [authenticated, setAuthenticated] = useState(false);

  const checkAuth = async () => {
    setLoading(true);
    try {
      const status = await apiFetch<{ needSetup: boolean }>('/api/auth/status');
      setNeedSetup(status.needSetup);
      if (status.needSetup) {
        clearToken();
        setAuthenticated(false);
      } else if (getToken()) {
        try {
          await apiFetch('/api/auth/me');
          setAuthenticated(true);
        } catch {
          clearToken();
          setAuthenticated(false);
        }
      }
    } catch {
      setAuthenticated(false);
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    checkAuth();
  }, []);

  if (loading) {
    return (
      <div className="min-h-screen flex items-center justify-center bg-slate-950 text-slate-400 text-sm">
        Loading Prism...
      </div>
    );
  }

  return (
    <BrowserRouter>
      <Routes>
        <Route path="/share/:slug" element={<PublicSharePage />} />
        <Route
          path="/websites/:id"
          element={authenticated ? <WebsiteDetailPage /> : <Navigate to="/" replace />}
        />
        <Route
          path="/settings"
          element={authenticated ? <SettingsPage /> : <Navigate to="/" replace />}
        />
        <Route
          path="/"
          element={
            authenticated ? (
              <DashboardPage onLogout={() => setAuthenticated(false)} />
            ) : (
              <AuthPage
                needSetup={needSetup}
                onAuthenticated={() => {
                  setNeedSetup(false);
                  setAuthenticated(true);
                }}
              />
            )
          }
        />
        <Route path="*" element={<Navigate to="/" replace />} />
      </Routes>
    </BrowserRouter>
  );
};

export default App;

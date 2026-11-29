import { Routes, Route, Navigate } from 'react-router-dom';
import { useAuthStore } from './state/authStore';
import Landing from './pages/Landing';
import Lobby from './pages/Lobby';
import GameRoom from './pages/GameRoom';
import JoinByCode from './pages/JoinByCode';
import NotFound from './pages/NotFound';

function PrivateRoute({ children }: { children: React.ReactNode }) {
  const { playerId, roomId } = useAuthStore();
  
  if (!playerId || !roomId) {
    return <Navigate to="/" replace />;
  }
  
  return <>{children}</>;
}

function App() {
  return (
    <div className="app">
      <Routes>
        {/* Game selection lives in the standalone portal; the game root
            redirects straight into Kobayakawa. */}
        <Route path="/" element={<Navigate to="/kobayakawa" replace />} />
        <Route path="/kobayakawa" element={<Landing />} />
        <Route path="/join/:roomCode" element={<JoinByCode />} />
        <Route
          path="/room/:roomCode"
          element={
            <PrivateRoute>
              <Lobby />
            </PrivateRoute>
          }
        />
        <Route
          path="/game/:gameId"
          element={
            <PrivateRoute>
              <GameRoom />
            </PrivateRoute>
          }
        />
        <Route path="*" element={<NotFound />} />
      </Routes>
    </div>
  );
}

export default App;
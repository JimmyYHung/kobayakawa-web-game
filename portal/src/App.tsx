import { Routes, Route, Link } from 'react-router-dom';
import GameSelectPage from './pages/GameSelectPage';

function NotFound() {
  return (
    <div className="game-select">
      <div className="game-select-header">
        <h1 className="game-select-title">找不到頁面</h1>
        <p className="game-select-subtitle">
          <Link to="/">返回遊戲大廳</Link>
        </p>
      </div>
    </div>
  );
}

function App() {
  return (
    <Routes>
      <Route path="/" element={<GameSelectPage />} />
      <Route path="*" element={<NotFound />} />
    </Routes>
  );
}

export default App;
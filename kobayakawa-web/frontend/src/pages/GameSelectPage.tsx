import { useNavigate } from 'react-router-dom';
import GameCard from '../components/GameCard';

export default function GameSelectPage() {
  const navigate = useNavigate();

  return (
    <div className="game-select">
      <header className="game-select-header">
        <h1 className="game-select-title">遊戲大廳</h1>
        <p className="game-select-subtitle">選擇一款遊戲開始</p>
      </header>

      <div className="game-select-grid">
        <GameCard
          title="小早川"
          subtitle="Kobayakawa - 策略心理博弈卡牌遊戲"
          logoSrc="/logos/kobayakawa.png"
          logoAlt="小早川 Kobayakawa"
          onClick={() => navigate('/kobayakawa')}
        />
      </div>
    </div>
  );
}
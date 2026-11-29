import GameCard from '../components/GameCard';

export default function GameSelectPage() {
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
          logoSrc={`${import.meta.env.BASE_URL}logos/kobayakawa.png`}
          logoAlt="小早川 Kobayakawa"
          onClick={() => {
            // 同 origin 導向由 Vite 服務的小早川前端（public/kobayakawa/）
            window.location.assign('/kobayakawa/');
          }}
        />
      </div>
    </div>
  );
}
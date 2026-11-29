interface GameCardProps {
  title: string;
  subtitle: string;
  logoSrc: string;
  logoAlt: string;
  onClick: () => void;
}

export default function GameCard({ title, subtitle, logoSrc, logoAlt, onClick }: GameCardProps) {
  return (
    <button
      type="button"
      className="game-card"
      onClick={onClick}
      aria-label={`進入 ${title}`}
    >
      <div className="game-card-logo">
        <img
          src={logoSrc}
          alt={logoAlt}
          className="game-card-img"
          onError={(e) => {
            (e.currentTarget as HTMLImageElement).style.display = 'none';
          }}
        />
      </div>
      <div className="game-card-info">
        <h2 className="game-card-title">{title}</h2>
        <p className="game-card-subtitle">{subtitle}</p>
      </div>
    </button>
  );
}
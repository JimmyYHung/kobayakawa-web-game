import { useEffect, useState, useCallback } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { gameApi, GameStateResponse, GameAction, BetDecision } from '../api/client';
import { useAuthStore } from '../state/authStore';
import { useGameStore, useCurrentPlayer, usePlayersInOrder, useFightingPlayers, useCurrentActor } from '../state/gameStore';
import { useWebSocket } from '../ws/client';

export default function GameRoom() {
  const { gameId } = useParams<{ gameId: string }>();
  const navigate = useNavigate();
  const { playerId, roomId, token, clearAuth } = useAuthStore();
  const { connect, disconnect, send, on, isConnected } = useWebSocket();
  const game = useGameStore((state) => state.game);
  const pendingDraw = useGameStore((state) => state.pendingDrawCard);
  const currentPlayer = useCurrentPlayer();
  const playersInOrder = usePlayersInOrder();
  const fightingPlayers = useFightingPlayers();
  const currentActor = useCurrentActor();
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [showReplay, setShowReplay] = useState(false);
  const [replayData, setReplayData] = useState<{ winner: string | null; details: any } | null>(null);

  // Fetch initial game state
  useEffect(() => {
    if (!gameId || !playerId || !token) {
      navigate('/');
      return;
    }

    connect();

    const fetchState = async () => {
      try {
        const state = await gameApi.getState(gameId, playerId);
        useGameStore.getState().setGame(state);
      } catch (err) {
        setError(err instanceof Error ? err.message : '載入遊戲失敗');
      } finally {
        setLoading(false);
      }
    };

    fetchState();

    // Subscribe to WebSocket events
    const unsubState = on('state_updated', (msg) => {
      useGameStore.getState().setGame(msg.visible_state);
    });

    const unsubPhase = on('phase_changed', (msg) => {
      useGameStore.getState().updateGame({ phase: msg.phase as any, round: msg.round });
    });

    const unsubTurn = on('turn_changed', (msg) => {
      useGameStore.getState().updateGame({ currentActor: msg.current_actor });
    });

    const unsubCardDrawn = on('card_drawn', (msg) => {
      if (msg.visible_to === playerId && msg.card !== null) {
        useGameStore.getState().setPendingDraw(msg.card);
      }
    });

    const unsubCardDiscarded = on('card_discarded', () => {
      useGameStore.getState().setPendingDraw(null);
    });

    const unsubRoundResolved = on('round_resolved', (msg) => {
      useGameStore.getState().setPendingDraw(null);
      setReplayData({ winner: msg.winner, details: msg.details });
      setShowReplay(true);
      setTimeout(() => setShowReplay(false), 3000);
    });

    const unsubGameFinished = on('game_finished', (msg) => {
      setReplayData({ winner: msg.winner, details: { final_scores: msg.final_scores } });
      setShowReplay(true);
    });

    const unsubError = on('error', (msg) => {
      setError(`${msg.code}: ${msg.message}`);
      setTimeout(() => setError(null), 5000);
    });

    return () => {
      unsubState();
      unsubPhase();
      unsubTurn();
      unsubCardDrawn();
      unsubCardDiscarded();
      unsubRoundResolved();
      unsubGameFinished();
      unsubError();
      disconnect();
    };
  }, [gameId, playerId, token, connect, disconnect, on, navigate]);

  const handleAction = useCallback(async (action: GameAction) => {
    if (!gameId || !playerId) return;
    try {
      await gameApi.action(gameId, playerId, {
        request_id: crypto.randomUUID(),
        action,
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : '行動失敗');
    }
  }, [gameId, playerId]);

  const handleBet = useCallback(async (decision: BetDecision) => {
    if (!gameId || !playerId) return;
    try {
      await gameApi.bet(gameId, playerId, {
        request_id: crypto.randomUUID(),
        decision,
      });
    } catch (err) {
      setError(err instanceof Error ? err.message : '下注失敗');
    }
  }, [gameId, playerId]);

  const handleNewGame = () => {
    if (!roomId) return;
    navigate(`/room/${roomId}`);
  };

  if (loading) {
    return (
      <div className="main-content text-center" style={{ paddingTop: '100px' }}>
        <div className="card" style={{ maxWidth: '300px', margin: '0 auto' }}>
          <p>載入遊戲中...</p>
        </div>
      </div>
    );
  }

  if (!game) {
    return (
      <div className="main-content text-center">
        <div className="card" style={{ maxWidth: '400px', margin: '0 auto' }}>
          <p>遊戲不存在</p>
          <button className="btn btn-primary mt-4" onClick={handleNewGame}>
            返回大廳
          </button>
        </div>
      </div>
    );
  }

  const isMyTurn = game.isMyTurn && game.phase === 'action';
  const canBet = game.canBet && game.phase === 'betting';
  const isFinished = game.phase === 'finished';

  return (
    <div className="main-content">
      {/* Error banner */}
      {error && (
        <div className="card mb-4" style={{ borderColor: 'var(--color-error)', background: '#fdf2f2' }}>
          <p style={{ color: 'var(--color-error)' }}>{error}</p>
        </div>
      )}

      {/* Round & Phase Indicator */}
      <div className="round-indicator">
        <span className="round-badge">第 {game.round} / 7 回合</span>
        <span className="phase-badge">{getPhaseLabel(game.phase)}</span>
      </div>

      {/* Game Table */}
      <div className="game-table">
        {/* Center Area: Kobayakawa & Pot */}
        <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', marginBottom: '24px' }}>
          <div className="pot-area">
            <p className="pot-label">中央獎池</p>
            <p className="pot-value">{game.pot} 金幣</p>
          </div>
          
          {game.kobayakawa !== null && (
            <div style={{ marginTop: '16px' }}>
              <p className="pot-label" style={{ color: 'var(--color-gold-dark)' }}>小早川</p>
              <div className="playing-card kobayakawa">{game.kobayakawa}</div>
            </div>
          )}

          <p className="text-muted" style={{ marginTop: '12px', fontSize: '14px' }}>
            牌庫剩餘：{game.deckCount} 張 | 本回合下注：{game.roundBets} 金幣
          </p>
        </div>

        {/* Players around the table */}
        <div style={{ display: 'flex', justifyContent: 'center', gap: '16px', flexWrap: 'wrap', marginTop: '24px' }}>
          {playersInOrder.map((player) => (
            <PlayerArea
              key={player.id}
              player={player}
              isCurrentPlayer={player.id === playerId}
              isCurrentActor={game.currentActor === player.id}
              isMyTurn={isMyTurn}
              gamePhase={game.phase}
              pendingDraw={pendingDraw}
              kobayakawa={game.kobayakawa}
              onAction={handleAction}
              onBet={handleBet}
            />
          ))}
        </div>

        {/* Action Buttons for current player */}
        {isMyTurn && currentPlayer && (
          <div className="action-buttons">
            {pendingDraw !== null ? (
              <>
                <button
                  className="btn btn-primary"
                  onClick={() => handleAction({ type: 'draw_and_discard', keep: 'hand' })}
                >
                  保留原手牌 ({currentPlayer.hand})
                </button>
                <button
                  className="btn btn-gold"
                  onClick={() => handleAction({ type: 'draw_and_discard', keep: 'drawn' })}
                >
                  保留抽到的牌 ({pendingDraw})
                </button>
              </>
            ) : (
              <>
                <button
                  className="btn btn-primary"
                  onClick={() => handleAction({ type: 'draw_and_discard', keep: null })}
                >
                  抽牌並棄牌
                </button>
                <button
                  className="btn btn-secondary"
                  onClick={() => handleAction({ type: 'replace_kobayakawa' })}
                >
                  更換小早川
                </button>
              </>
            )}
          </div>
        )}

        {/* Betting Buttons */}
        {canBet && currentPlayer && (
          <div className="action-buttons">
            {currentPlayer.canBet ? (
              <>
                <button
                  className="btn btn-gold"
                  onClick={() => handleBet('fight')}
                >
                  參戰 ({game.betCost} 金幣)
                </button>
                <button
                  className="btn btn-outline"
                  onClick={() => handleBet('pass')}
                >
                  棄權
                </button>
              </>
            ) : (
              <button className="btn btn-secondary" disabled>
                金幣不足，無法參戰
              </button>
            )}
          </div>
        )}

        {/* Event Log */}
        <div className="event-log">
          <div style={{ fontWeight: '700', marginBottom: '8px', color: 'var(--color-secondary)' }}>
            遊戲紀錄
          </div>
          {/* Events would be displayed here from gameStore */}
        </div>
      </div>

      {/* Replay Modal */}
      {showReplay && replayData && (
        <div className="modal-overlay" onClick={() => setShowReplay(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h3 style={{ marginBottom: '16px', textAlign: 'center' }}>
              {replayData.winner ? '回合結束' : '無人參戰'}
            </h3>
            {replayData.winner && (
              <div style={{ textAlign: 'center', marginBottom: '16px' }}>
                <p>贏家：{replayData.details?.winner_seat ? `玩家 ${replayData.details.winner_seat}` : '未知'}</p>
                <p>手牌：{replayData.details?.winner_hand} → 有效值：{replayData.details?.winner_effective}</p>
                <p>獲得：{replayData.details?.pot_awarded} 金幣</p>
              </div>
            )}
            {replayData.details?.final_scores && (
              <div style={{ textAlign: 'center', marginBottom: '16px' }}>
                <h4>最終排名</h4>
                {replayData.details.final_scores.map((p: any, i: number) => (
                  <p key={p.id} style={{ fontWeight: i === 0 ? '700' : '400' }}>
                    {i + 1}. {p.name} - {p.coins} 金幣
                  </p>
                ))}
              </div>
            )}
            <button className="btn btn-primary w-full mt-4" onClick={() => setShowReplay(false)}>
              繼續
            </button>
          </div>
        </div>
      )}

      {/* Game Finished */}
      {isFinished && (
        <div className="modal-overlay">
          <div className="modal">
            <h3 style={{ marginBottom: '16px', textAlign: 'center' }}>遊戲結束</h3>
            <div style={{ textAlign: 'center', marginBottom: '24px' }}>
              {game.finalWinner ? (
                <p style={{ fontSize: '24px', fontWeight: '700', color: 'var(--color-primary)' }}>
                  🏆 {playersInOrder.find(p => p.id === game.finalWinner)?.name} 獲勝！
                </p>
              ) : (
                <p style={{ fontSize: '24px', fontWeight: '700', color: 'var(--color-primary)' }}>
                  🤝 平手共同勝利！
                </p>
              )}
            </div>
            <div style={{ marginBottom: '24px' }}>
              <h4>最終排名</h4>
              {playersInOrder
                .sort((a, b) => b.coins - a.coins)
                .map((p, i) => (
                  <div key={p.id} style={{ display: 'flex', justifyContent: 'space-between', padding: '8px', borderBottom: '1px solid var(--color-border)' }}>
                    <span>{i + 1}. {p.name}</span>
                    <span style={{ fontWeight: '700', color: 'var(--color-gold-dark)' }}>{p.coins} 金幣</span>
                  </div>
                ))}
            </div>
            <button className="btn btn-primary w-full" onClick={handleNewGame}>
              再玩一場
            </button>
          </div>
        </div>
      )}
    </div>
  );
}

interface PlayerAreaProps {
  player: {
    id: string;
    seat: number;
    name: string;
    connected: boolean;
    coins: number;
    hand: number | null;
    pendingDraw: number | null;
    discarded: number[];
    hasActed: boolean;
    bet: 'fight' | 'pass' | null;
    roundsWon: number;
    isReady: boolean;
  };
  isCurrentPlayer: boolean;
  isCurrentActor: boolean;
  isMyTurn: boolean;
  gamePhase: string;
  pendingDraw: number | null;
  kobayakawa: number | null;
  onAction: (action: GameAction) => void;
  onBet: (decision: BetDecision) => void;
}

function PlayerArea({
  player,
  isCurrentPlayer,
  isCurrentActor,
  isMyTurn,
  gamePhase,
  pendingDraw,
  kobayakawa,
}: PlayerAreaProps) {
  const showHand = isCurrentPlayer || gamePhase === 'reveal' || gamePhase === 'resolution' || gamePhase === 'roundEnd' || gamePhase === 'finished';
  const showBet = gamePhase === 'reveal' || gamePhase === 'resolution' || gamePhase === 'roundEnd' || gamePhase === 'finished' || isCurrentPlayer;

  return (
    <div
      className={`player-area ${isCurrentActor ? 'current-turn' : ''} ${player.hasActed ? 'acted' : ''}`}
      style={{
        opacity: player.connected ? 1 : 0.6,
        borderColor: isCurrentActor ? 'var(--color-gold)' : player.hasActed ? 'var(--color-success)' : 'var(--color-border)',
      }}
    >
      <div className="player-name">{player.name} {player.seat === 1 && '👑'}</div>
      
      <div className="player-coins">
        <span className="coin-icon" />
        {player.coins}
      </div>

      {showHand && player.hand !== null && (
        <div className="player-hand">
          <div className={`card ${isCurrentPlayer && pendingDraw ? 'hidden' : ''}`}>
            {player.hand}
          </div>
        </div>
      )}

      {!showHand && (
        <div className="player-hand">
          <div className="playing-card hidden">?</div>
        </div>
      )}

      {isCurrentPlayer && pendingDraw !== null && (
        <div className="player-hand" style={{ marginTop: '8px' }}>
          <div className="card" style={{ borderColor: 'var(--color-gold)', background: '#fff9e6' }}>
            {pendingDraw}
          </div>
          <p style={{ fontSize: '12px', color: 'var(--color-text-muted)', marginTop: '4px' }}>抽到的牌</p>
        </div>
      )}

      {player.discarded.length > 0 && (
        <div style={{ marginTop: '8px', display: 'flex', gap: '4px', justifyContent: 'center' }}>
          {player.discarded.map((card, i) => (
            <div key={i} className="playing-card discarded" style={{ width: '32px', height: '46px', fontSize: '14px' }}>
              {card}
            </div>
          ))}
        </div>
      )}

      {showBet && player.bet && (
        <div style={{ marginTop: '8px', padding: '4px 8px', borderRadius: 'var(--radius-sm)', fontSize: '12px', fontWeight: '600',
          background: player.bet === 'fight' ? '#fee' : '#efe',
          color: player.bet === 'fight' ? 'var(--color-error)' : 'var(--color-success)'
        }}>
          {player.bet === 'fight' ? '⚔️ 參戰' : '🛡️ 棄權'}
        </div>
      )}

      {!player.connected && (
        <div style={{ marginTop: '8px', color: 'var(--color-error)', fontSize: '12px' }}>
          離線中
        </div>
      )}

      {player.roundsWon > 0 && (
        <div style={{ marginTop: '8px', fontSize: '12px', color: 'var(--color-gold-dark)' }}>
          🏆 {player.roundsWon} 勝
        </div>
      )}
    </div>
  );
}

function getPhaseLabel(phase: string): string {
  const labels: Record<string, string> = {
    lobby: '大廳',
    setup: '準備中',
    action: '行動階段',
    betting: '下注階段',
    reveal: '翻牌',
    resolution: '結算中',
    roundEnd: '回合結束',
    finished: '遊戲結束',
  };
  return labels[phase] || phase;
}
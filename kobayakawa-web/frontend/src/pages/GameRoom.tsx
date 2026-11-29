import { useEffect, useState, useCallback } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import type { GameState } from '../state/gameStore';
import { gameApi, GameAction, BetDecision, GameStateResponse } from '../api/client';
import { useAuthStore } from '../state/authStore';
import { useGameStore, useCurrentPlayer, usePlayersInOrder, useAiPhase, useAiThinkingPlayer, useIsAiActive } from '../state/gameStore';
import { wsClient } from '../ws/client';
import { shouldShowDevTools, shouldLogStateChanges } from '../config/debug';

function toGameState(s: GameStateResponse): GameState {
  if (shouldLogStateChanges()) {
    console.log('[toGameState] Raw players data:', s.players);
  }
  const players = s.players.map((p) => {
    if (shouldLogStateChanges()) {
      console.log(`[toGameState] Mapping player ${p.name} (seat ${p.seat}): bet =`, p.bet);
    }
    return {
      id: String(p.id),
      seat: p.seat,
      name: p.name,
      connected: p.connected,
      coins: p.coins,
      hand: p.hand,
      pendingDraw: p.pending_draw,
      discarded: [...p.discarded],
      hasActed: p.has_acted,
      bet: p.bet,
      roundsWon: p.rounds_won,
      isReady: p.is_ready,
      controller: p.controller,
    };
  });

  return {
    gameId: String(s.game_id),
    roomId: String(s.room_id),
    roomCode: s.room_code,
    phase: s.phase as GameState['phase'],
    flowState: s.flow_state as GameState['flowState'],
    round: s.round,
    deckCount: s.deck_count,
    discardPile: [...s.discard_pile],
    kobayakawa: s.kobayakawa,
    pot: s.pot,
    roundBets: s.round_bets,
    currentActor: s.current_actor,
    currentBettor: s.current_bettor,
    startingPlayer: s.starting_player,
    winner: s.winner,
    finalWinner: s.final_winner,
    players,
    isMyTurn: s.is_my_turn,
    canBet: s.can_bet,
    betCost: s.bet_cost,
  };
}

export default function GameRoom() {
  const { gameId } = useParams<{ gameId: string }>();
  const navigate = useNavigate();
  const { playerId, roomId, token } = useAuthStore();
  const game = useGameStore((state) => state.game);
  const currentPlayer = useCurrentPlayer();
  const pendingDraw = currentPlayer?.pendingDraw ?? null;
  const playersInOrder = usePlayersInOrder();
  const aiPhase = useAiPhase();
  const aiThinkingPlayer = useAiThinkingPlayer();
  const isAiActive = useIsAiActive();
  const [loading, setLoading] = useState(true);
const [error, setError] = useState<string | null>(null);
const [actionLoading, setActionLoading] = useState(false);
const [showReplay, setShowReplay] = useState(false);
const [replayData, setReplayData] = useState<{ winner: string | null; details: Record<string, unknown> } | null>(null);
const [revealResult, setRevealResult] = useState<{ winner: string | null; winnerSeat: number | null; potAwarded: number } | null>(null);

  // Keep the derived AI overlay in sync with the authoritative server state.
  useEffect(() => {
    if (!game) return;
    const flow = game.flowState || 'player_turn'; // Fallback to player_turn if undefined
    let phase: 'player_turn' | 'ai_thinking' | 'ai_acting' | 'game_over' = 'player_turn';
    let thinkingPlayer: string | null = null;
    if (flow === 'ai_thinking' || flow === 'ai_acting') {
      phase = flow;
      thinkingPlayer =
        game.phase === 'action' ? game.currentActor : game.currentBettor;
    } else if (flow === 'game_over' || game.phase === 'finished') {
      phase = 'game_over';
    }
    if (shouldLogStateChanges()) {
      console.log('[GameRoom] Setting AI state:', { flow, phase, thinkingPlayer });
    }
    useGameStore.getState().setAiState(phase, thinkingPlayer);
  }, [game]);

  // Fetch initial game state and connect WebSocket
  useEffect(() => {
    if (!gameId || !playerId || !token || !roomId) {
      navigate('/');
      return;
    }

    // Connect WebSocket
    wsClient.connect(roomId, playerId, token);

    const fetchState = async () => {
      try {
        const state = await gameApi.getState(gameId, playerId);
        useGameStore.getState().setGame(toGameState(state));
      } catch (err) {
        setError(err instanceof Error ? err.message : '載入遊戲失敗');
      } finally {
        setLoading(false);
      }
    };

    fetchState();

    // Subscribe to WebSocket events
    const unsubState = wsClient.on('state_updated', (msg) => {
      if (shouldLogStateChanges()) {
        console.log('[GameRoom] Received state_updated:', msg.visible_state);
      }
      const visibleState = msg.visible_state as GameStateResponse;
      useGameStore.getState().setGame(toGameState(visibleState));

      // 若已進入 reveal 但尚未收到 cards_revealed（例如第一回合 WS 訊息尚未送達），
      // 透過 REST API 補抓事件，確保贏家與金幣能正確顯示。
      if (visibleState.phase === 'reveal' && revealResult === null) {
        gameApi.getEvents(gameId, playerId).then(({ events }) => {
          const revealEvent = events.find(
            (e) => e.phase === 'reveal' && e.event_type === 'cards_revealed'
          );
          if (revealEvent) {
            const p = revealEvent.payload as Record<string, unknown>;
            setRevealResult({
              winner: (p['winner'] as string) ?? null,
              winnerSeat: (p['winner_seat'] as number) ?? null,
              potAwarded: (p['pot_awarded'] as number) ?? 0,
            });
          }
        });
      }
    });

    const unsubCardsRevealed = wsClient.on('cards_revealed', (msg) => {
      setRevealResult({
        winner: msg.winner ?? null,
        winnerSeat: msg.winner_seat ?? null,
        potAwarded: msg.pot_awarded ?? 0,
      });
    });

    const unsubPhase = wsClient.on('phase_changed', (msg) => {
      useGameStore.getState().updateGame({ phase: msg.phase as GameState['phase'], round: msg.round as number });
    });

    const unsubTurn = wsClient.on('turn_changed', (msg) => {
      useGameStore.getState().updateGame({ currentActor: msg.current_actor as string | null });
    });

    const unsubRoundResolved = wsClient.on('round_resolved', (msg) => {
      setReplayData({ winner: msg.winner as string | null, details: msg.details as Record<string, unknown> });
      setShowReplay(true);
      setTimeout(() => setShowReplay(false), 3000);
    });

    const unsubGameFinished = wsClient.on('game_finished', (msg) => {
      setReplayData({ winner: msg.winner as string | null, details: { final_scores: msg.final_scores } as Record<string, unknown> });
      setShowReplay(true);
    });

    const unsubError = wsClient.on('error', (msg) => {
      setError(`${msg.code}: ${msg.message}`);
      setTimeout(() => setError(null), 5000);
    });

    return () => {
      unsubState();
      unsubCardsRevealed();
      unsubPhase();
      unsubTurn();
      unsubRoundResolved();
      unsubGameFinished();
      unsubError();
      wsClient.disconnect();
    };
  }, [gameId, playerId, token, roomId, navigate]);

  const handleAction = useCallback(async (action: GameAction) => {
    if (shouldLogStateChanges()) {
      console.log('[GameRoom] handleAction called:', { action, gameId, playerId, isAiActive, 'game?.isMyTurn': game?.isMyTurn });
    }
    if (!gameId || !playerId) return;
    // Reject human input while an AI is resolving its turn.
    if (isAiActive) {
      setError('AI 思考中，請稍候');
      return;
    }
    if (!game?.isMyTurn) {
      setError('現在不是你的回合');
      return;
    }
    const controller = new AbortController();
    const timeoutId = setTimeout(() => controller.abort(), 10000);
    setActionLoading(true);
    try {
      await gameApi.action(gameId, playerId, {
        request_id: crypto.randomUUID(),
        action,
      }, controller.signal);
      // Refresh state after action completes (server may not broadcast via WS).
      const freshState = await gameApi.getState(gameId, playerId);
      useGameStore.getState().setGame(toGameState(freshState));
    } catch (err) {
      if (err instanceof Error && err.name === 'AbortError') {
        setError('行動逾時，請再試一次');
      } else {
        setError(err instanceof Error ? err.message : '行動失敗');
      }
    } finally {
      clearTimeout(timeoutId);
      setActionLoading(false);
    }
  }, [gameId, playerId, game?.isMyTurn, isAiActive]);

  const handleBet = useCallback(async (decision: BetDecision) => {
    if (!gameId || !playerId) return;
    if (isAiActive) {
      setError('AI 思考中，請稍候');
      return;
    }
    if (!game?.canBet) {
      setError('現在無法下注');
      return;
    }
    const controller = new AbortController();
    const timeoutId = setTimeout(() => controller.abort(), 10000);
    setActionLoading(true);
    try {
      await gameApi.bet(gameId, playerId, {
        request_id: crypto.randomUUID(),
        decision,
      }, controller.signal);
    } catch (err) {
      if (err instanceof Error && err.name === 'AbortError') {
        setError('下注逾時，請再試一次');
      } else {
        setError(err instanceof Error ? err.message : '下注失敗');
      }
    } finally {
      clearTimeout(timeoutId);
      setActionLoading(false);
    }
  }, [gameId, playerId, game?.canBet, isAiActive]);

  const handleContinueRound = useCallback(async () => {
    if (!gameId || actionLoading) return;
    
    setActionLoading(true);
    setError(null);
    
    try {
      await gameApi.continueRound(gameId);
      // State will be updated via WebSocket
    } catch (err) {
      console.error('[GameRoom] Failed to continue round:', err);
      setError(err instanceof Error ? err.message : '繼續遊戲失敗');
    } finally {
      setActionLoading(false);
    }
  }, [gameId, actionLoading]);

  const handleNewGame = () => {
    if (!game?.roomCode) return;
    navigate(`/room/${game.roomCode}`);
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

  const isMyTurn = game.isMyTurn && game.phase === 'action' && aiPhase === 'player_turn';
  const canBet = game.canBet && game.phase === 'betting' && aiPhase === 'player_turn';
  const isFinished = game.phase === 'finished';

  // Debug logging for button state
  if (shouldLogStateChanges()) {
    console.log('[GameRoom] Button state:', {
      isMyTurn,
      'game.isMyTurn': game.isMyTurn,
      'game.phase': game.phase,
      aiPhase,
      isAiActive,
      actionLoading,
      currentPlayer: currentPlayer?.name,
      'game.currentActor': game.currentActor,
      playerId,
    });
  }

  // Debug UI - only show if debug is enabled
  const debugInfo = shouldShowDevTools() ? (
    <div style={{ 
      position: 'fixed', 
      bottom: '10px', 
      right: '10px', 
      background: '#fff', 
      padding: '10px', 
      border: '2px solid #000', 
      borderRadius: '5px',
      fontSize: '12px',
      maxWidth: '400px',
      zIndex: 9999,
      fontFamily: 'monospace',
      maxHeight: '80vh',
      overflow: 'auto'
    }}>
      <div><strong>Debug Info:</strong></div>
      <div>isMyTurn: {String(isMyTurn)}</div>
      <div>game.isMyTurn: {String(game.isMyTurn)}</div>
      <div>game.phase: {game.phase}</div>
      <div>aiPhase: {aiPhase}</div>
      <div>isAiActive: {String(isAiActive)}</div>
      <div>actionLoading: {String(actionLoading)}</div>
      <div>currentPlayer: {currentPlayer?.name || 'null'} (seat {currentPlayer?.seat})</div>
      <div>game.currentActor: {game.currentActor || 'null'}</div>
      <div>game.currentBettor: {game.currentBettor || 'null'}</div>
      <div>game.startingPlayer: {game.startingPlayer || 'null'}</div>
      <div>playerId: {playerId || 'null'}</div>
      <div>Match: {String(game.currentActor === playerId)}</div>
      <div style={{ borderTop: '1px solid #ccc', marginTop: '5px', paddingTop: '5px' }}>
        <strong>Betting:</strong>
      </div>
      <div>game.canBet: {String(game.canBet)}</div>
      <div>canBet (computed): {String(canBet)}</div>
      <div>currentPlayer?.bet: {currentPlayer?.bet || 'null'}</div>
      <div>currentPlayer?.coins: {currentPlayer?.coins ?? 'null'}</div>
      <div style={{ borderTop: '1px solid #ccc', marginTop: '5px', paddingTop: '5px' }}>
        <strong>All Players:</strong>
      </div>
      {playersInOrder.map((p) => (
        <div key={p.id} style={{ fontSize: '11px', padding: '2px 0' }}>
          Seat {p.seat}: {p.name} ({p.controller}) - bet: {p.bet || 'none'}, coins: {p.coins}
        </div>
      ))}
    </div>
  ) : null;

  return (
    <div className="main-content game-room-shell">
      {debugInfo}
      {/* Error banner */}
      {error && (
        <div className="card mb-4" style={{ borderColor: 'var(--color-error)', background: '#fdf2f2' }}>
          <p style={{ color: 'var(--color-error)' }}>{error}</p>
        </div>
      )}

      {/* AI thinking indicator */}
      {isAiActive && aiThinkingPlayer && (
        <div className="card mb-4" style={{ borderColor: 'var(--color-warning)', background: '#fffdf2', textAlign: 'center' }}>
          <p style={{ color: 'var(--color-warning)', fontWeight: '700', margin: 0 }}>
            🤖 AI 思考中…（{aiThinkingPlayer}）
          </p>
        </div>
      )}

      {/* Round & Phase Indicator */}
      <div className="round-indicator">
        <span className="round-badge">第 {game.round} / 7 回合</span>
        <span className="phase-badge">{getPhaseLabel(game.phase)}</span>
        {aiPhase !== 'player_turn' && (
          <span className="phase-badge" style={{ background: 'var(--color-warning)', color: '#000' }}>
            {aiPhase === 'ai_thinking' ? 'AI 思考中' : 'AI 行動中'}
          </span>
        )}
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
              isCurrentBettor={game.currentBettor === player.id}
              gamePhase={game.phase}
              pendingDraw={pendingDraw}
              onAction={handleAction}
              onBet={handleBet}
            />
          ))}
          {/* Reveal Phase - Continue Button (placed to the right of the rightmost player) */}
          {game.phase === 'reveal' && !isAiActive && (
            <div style={{ 
              display: 'flex',
              flexDirection: 'column',
              alignItems: 'center',
              minWidth: 260,
              padding: '20px',
              background: 'linear-gradient(135deg, #fff9e6 0%, #ffe4b5 100%)',
              border: '2px solid var(--color-gold)',
              borderRadius: 'var(--radius-md)',
              boxShadow: 'var(--shadow-md)'
            }}>
              <h3 style={{ color: 'var(--color-gold-dark)', marginBottom: '12px', fontSize: '20px', textAlign: 'center' }}>
                🎴 手牌揭露
              </h3>
              <p style={{ marginBottom: '12px', fontSize: '15px', color: 'var(--color-text)', textAlign: 'center' }}>
                所有參戰玩家的手牌已揭露，請確認結果
              </p>
              {revealResult && (
                <div style={{ marginBottom: '16px', fontSize: '16px', lineHeight: '1.7', textAlign: 'center' }}>
                  {revealResult.winner !== null && revealResult.winnerSeat !== null ? (
                    <>
                      <p style={{ margin: 0, fontWeight: '700', color: 'var(--color-gold-dark)' }}>
                        🏆 本回合贏家：{revealResult.winnerSeat} 號（
                        {playersInOrder.find((p) => p.id === revealResult.winner)?.name ?? '未知'}）
                      </p>
                      <p style={{ margin: 0, color: 'var(--color-text)' }}>
                        獲得 {revealResult.potAwarded} 金幣
                      </p>
                    </>
                  ) : (
                    <p style={{ margin: 0, color: 'var(--color-text)' }}>
                      本回合無人參戰，獎池保留
                    </p>
                  )}
                </div>
              )}
              <button
                className="btn btn-primary"
                style={{ fontSize: '16px', padding: '10px 24px' }}
                onClick={handleContinueRound}
                disabled={actionLoading}
              >
                {actionLoading ? '處理中...' : '繼續 →'}
              </button>
            </div>
          )}
        </div>

        {/* Action Buttons for current player */}
        {game.phase === 'action' && !isMyTurn && currentPlayer && (
          <div className="card mb-4" style={{ background: '#fffdf2', borderColor: 'var(--color-warning)', textAlign: 'center' }}>
            <p style={{ color: 'var(--color-warning)', fontWeight: '700', margin: 0 }}>
              等待 {game.currentActor ? currentActorName(game.currentActor, playersInOrder) : '對手'} 行動中…
            </p>
          </div>
        )}
        {isMyTurn && currentPlayer && (
          <div className="action-buttons">
            {pendingDraw !== null ? (
              <>
                <button
                  className="btn btn-primary"
                  disabled={actionLoading}
                  onClick={() => handleAction({ type: 'draw_and_discard', keep: 'hand' })}
                >
                  {actionLoading ? '處理中…' : `保留原手牌 (${currentPlayer.hand})`}
                </button>
                <button
                  className="btn btn-gold"
                  disabled={actionLoading}
                  onClick={() => handleAction({ type: 'draw_and_discard', keep: 'drawn' })}
                >
                  {actionLoading ? '處理中…' : `保留抽到的牌 (${pendingDraw})`}
                </button>
              </>
            ) : (
              <>
                <button
                  className="btn btn-primary"
                  disabled={actionLoading}
                  onClick={() => {
                    if (shouldLogStateChanges()) {
                      console.log('[GameRoom] Draw button clicked');
                    }
                    handleAction({ type: 'draw_and_discard', keep: null });
                  }}
                >
                  {actionLoading ? '處理中…' : '抽牌並棄牌'}
                </button>
                <button
                  className="btn btn-secondary"
                  disabled={actionLoading}
                  onClick={() => {
                    if (shouldLogStateChanges()) {
                      console.log('[GameRoom] Replace kobayakawa button clicked');
                    }
                    handleAction({ type: 'replace_kobayakawa' });
                  }}
                >
                  {actionLoading ? '處理中…' : '更換小早川'}
                </button>
              </>
            )}
          </div>
        )}
        {game.phase === 'action' && !isMyTurn && !currentPlayer && (
          <div className="card mb-4" style={{ background: '#fffdf2', borderColor: 'var(--color-warning)', textAlign: 'center' }}>
            <p style={{ color: 'var(--color-warning)', fontWeight: '700', margin: 0 }}>
              等待對手行動中…
            </p>
          </div>
        )}

        {/* Betting Buttons */}
        {canBet && currentPlayer && (
          <div className="action-buttons">
            {currentPlayer.bet === 'fight' ? (
              <button className="btn btn-secondary" disabled>
                已參戰
              </button>
            ) : (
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
                <p>
                  贏家：{String(replayData.details.winner_seat ?? '未知')} 號（
                  {playersInOrder.find((p) => p.id === replayData.winner)?.name ?? '未知'}）
                </p>
                <p>
                  手牌：{String(replayData.details.winner_hand ?? '')} →
                  有效值：{String(replayData.details.winner_effective ?? '')}
                </p>
                <p>獲得：{String(replayData.details.pot_awarded ?? 0)} 金幣</p>
              </div>
            )}
            {(replayData.details.final_scores as unknown[]).map((p: unknown, i: number) => {
              const pp = p as Record<string, unknown>;
              return (
                <p key={String(pp.id)} style={{ fontWeight: i === 0 ? '700' : '400' }}>
                  {i + 1}. {String(pp.name)} - {Number(pp.coins)} 金幣
                </p>
              );
            })}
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
                  🏆 {playersInOrder.find((p) => p.id === game.finalWinner)?.name} 獲勝！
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
                .slice()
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
    controller: 'human' | 'ai';
  };
  isCurrentPlayer: boolean;
  isCurrentActor: boolean;
  isCurrentBettor: boolean;
  gamePhase: string;
  pendingDraw: number | null;
  onAction: (action: GameAction) => void;
  onBet: (decision: BetDecision) => void;
}

function PlayerArea({
  player,
  isCurrentPlayer,
  isCurrentActor,
  isCurrentBettor,
  gamePhase,
  pendingDraw,
}: PlayerAreaProps) {
  const showHand = isCurrentPlayer || gamePhase === 'reveal' || gamePhase === 'resolution' || gamePhase === 'roundEnd' || gamePhase === 'finished';
  const showBet = gamePhase === 'reveal' || gamePhase === 'resolution' || gamePhase === 'roundEnd' || gamePhase === 'finished' || isCurrentPlayer;

  return (
    <div
      className={`player-area ${isCurrentActor || isCurrentBettor ? 'current-turn' : ''} ${player.hasActed ? 'acted' : ''} ${player.controller === 'ai' ? 'ai-player' : ''}`}
      style={{
        opacity: player.connected ? 1 : 0.6,
        borderColor: (isCurrentActor || isCurrentBettor) ? 'var(--color-gold)' : player.hasActed ? 'var(--color-success)' : 'var(--color-border)',
      }}
    >
      <div className="player-name">{player.name} {player.seat === 1 && '👑'} {player.controller === 'ai' && '🤖'}</div>
      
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

function currentActorName(actorId: string, players: { id: string; name: string }[]): string {
  if (!players) return '對手';
  const actor = players.find((p) => p.id === actorId);
  return actor ? actor.name : '對手';
}

import { useEffect, useState } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { roomApi, type RoomResponse, type RoomSettings } from '../api/client';
import { useAuthStore } from '../state/authStore';
import { wsClient } from '../ws/client';

const AI_STRATEGIES: { value: number; label: string }[] = [
  { value: 0, label: '隨機 AI' },
  { value: 1, label: '啟發式 AI' },
];

export default function Lobby() {
  const { roomCode } = useParams<{ roomCode: string }>();
  const navigate = useNavigate();
  const { playerId, roomId, token, clearAuth } = useAuthStore();
  const [room, setRoom] = useState<RoomResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [copied, setCopied] = useState(false);
  const [showSettings, setShowSettings] = useState(false);
  const [settings, setSettings] = useState<RoomSettings | null>(null);
  const [isReady, setIsReady] = useState(false);
  const [readyPlayers, setReadyPlayers] = useState<Set<string>>(new Set());

  // Subscribe to WebSocket events
  useEffect(() => {
    if (!roomId || !playerId || !token) {
      navigate('/');
      return;
    }

    wsClient.connect(roomId, playerId, token);

    const unsubscribeGameStarted = wsClient.on('game_started', (msg) => {
      navigate(`/game/${msg.game_id}`);
    });

    const unsubscribeState = wsClient.on('state_updated', (msg) => {
      const state = msg.visible_state as any;
      if (state?.game_id) {
        // Game started, navigate to game room
        navigate(`/game/${state.game_id}`);
      }
    });

    const unsubscribeRoom = wsClient.on('room_updated', (msg) => {
      setRoom(msg.room);
      // Update ready players set
      if (msg.room.players) {
        const ready = new Set<string>(
          msg.room.players.filter((p: any) => p.is_ready).map((p: any) => p.id as string)
        );
        setReadyPlayers(ready);
      }
    });

    const unsubscribePlayerJoined = wsClient.on('player_joined', async (_msg) => {
      // Re-fetch full room data to get updated player list
      try {
        const data = await roomApi.getByCode(roomCode!);
        setRoom(data);
        const ready = new Set<string>(data.players.filter(p => p.is_ready).map(p => p.id));
        setReadyPlayers(ready);
      } catch (err) {
        console.error('Failed to refresh room:', err);
      }
    });

    const unsubscribePlayerLeft = wsClient.on('player_left', async (_msg) => {
      if (_msg.player_id === playerId) {
        clearAuth();
        navigate('/');
      } else {
        // Re-fetch full room data
        try {
          const data = await roomApi.getByCode(roomCode!);
          setRoom(data);
          const ready = new Set<string>(data.players.filter(p => p.is_ready).map(p => p.id));
          setReadyPlayers(ready);
        } catch (err) {
          console.error('Failed to refresh room:', err);
        }
      }
    });

    const unsubscribeHostChanged = wsClient.on('host_changed', (msg) => {
      setRoom((prev: RoomResponse | null) => (prev ? { ...prev, host_player_id: msg.new_host_id } : null));
    });

    const unsubscribePlayerReady = wsClient.on('player_ready', (msg) => {
      // Update local ready state if it's the current player
      if (msg.player_id === playerId) {
        setIsReady(msg.ready);
      }
      // Update ready players set
      setReadyPlayers((prev) => {
        const updated = new Set(prev);
        if (msg.ready) {
          updated.add(msg.player_id);
        } else {
          updated.delete(msg.player_id);
        }
        return updated;
      });
    });

    // Fetch initial room data
    const fetchRoom = async () => {
      try {
        const data = await roomApi.getByCode(roomCode!);
        setRoom(data);
        setSettings(data.settings);
        // Initialize ready players set
        const ready = new Set<string>(data.players.filter(p => p.is_ready).map(p => p.id));
        setReadyPlayers(ready);
        // Set current player's ready status
        const currentPlayer = data.players.find(p => p.id === playerId);
        if (currentPlayer) {
          setIsReady(currentPlayer.is_ready);
        }
      } catch (err) {
        setError(err instanceof Error ? err.message : '載入房間失敗');
      } finally {
        setLoading(false);
      }
    };

    fetchRoom();

    return () => {
      unsubscribeGameStarted();
      unsubscribeState();
      unsubscribeRoom();
      unsubscribePlayerJoined();
      unsubscribePlayerLeft();
      unsubscribeHostChanged();
      unsubscribePlayerReady();
      wsClient.disconnect();
    };
  }, [roomCode, roomId, playerId, token, navigate, clearAuth]);

  const handleReady = async (ready: boolean) => {
    if (!roomId || !playerId) return;
    try {
      await roomApi.setReady(roomId, playerId, ready);
      setIsReady(ready);
    } catch (err) {
      setError(err instanceof Error ? err.message : '操作失敗');
    }
  };

  const handleStartGame = async () => {
    if (!roomId || !playerId) return;
    try {
      const result = await roomApi.startGame(roomId, playerId);
      if (result?.game_id) {
        navigate(`/game/${result.game_id}`);
      }
    } catch (err) {
      setError(err instanceof Error ? err.message : '開始遊戲失敗');
    }
  };

  const handleLeave = async () => {
    if (!roomId || !playerId) return;
    try {
      await roomApi.leave(roomId, playerId);
      clearAuth();
      navigate('/');
    } catch (err) {
      setError(err instanceof Error ? err.message : '離開失敗');
    }
  };

  const handleCopyInvite = async () => {
    if (!room) return;
    const url = `${window.location.origin}/join/${room.code}`;
    await navigator.clipboard.writeText(url);
    setCopied(true);
    setTimeout(() => setCopied(false), 2000);
  };

  const handleUpdateSettings = async () => {
    if (!roomId || !playerId || !settings) return;
    try {
      await roomApi.updateSettings(roomId, playerId, settings);
      setShowSettings(false);
    } catch (err) {
      setError(err instanceof Error ? err.message : '更新設定失敗');
    }
  };

  const handleJoinAi = async (strategy: number) => {
    if (!roomCode) return;
    try {
      const res = await roomApi.joinAi(roomCode, strategy);
      if (res?.room) setRoom(res.room);
    } catch (err) {
      setError(err instanceof Error ? err.message : '加入 AI 失敗');
    }
  };

  const isHost = room?.host_player_id === playerId;

  // 真人玩家（不含房主，房主視為已準備）必須全部準備完成才能開始
  const humanPlayers = room?.players.filter((p) => p.controller !== 'ai') ?? [];
  const allHumansReady = humanPlayers.every(
    (p) => p.id === room?.host_player_id || readyPlayers.has(p.id) || p.is_ready
  );
  const canStart = room ? room.player_count >= 3 && allHumansReady : false;

  if (loading) {
    return (
      <div className="main-content text-center" style={{ paddingTop: '100px' }}>
        <div className="card" style={{ maxWidth: '300px', margin: '0 auto' }}>
          <p>載入中...</p>
        </div>
      </div>
    );
  }

  if (!room) {
    return (
      <div className="main-content text-center">
        <div className="card" style={{ maxWidth: '400px', margin: '0 auto' }}>
          <p>房間不存在或已結束</p>
          <button className="btn btn-primary mt-4" onClick={() => navigate('/')}>
            返回首頁
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="main-content">
      <div className="card mb-4">
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', flexWrap: 'wrap', gap: '16px' }}>
          <div>
            <h2 style={{ fontSize: '24px', fontWeight: '700', color: 'var(--color-primary)' }}>
              房間 {room.code}
            </h2>
            <p className="text-muted">座位：{room.player_count} / {room.max_players} 人</p>
          </div>
          <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
            <button className="btn btn-outline btn-sm" onClick={() => navigate('/')}>
              ← 返回遊戲選單
            </button>
            <button className="btn btn-secondary btn-sm" onClick={handleCopyInvite}>
              {copied ? '已複製!' : '複製邀請連結'}
            </button>
            {isHost && (
              <button className="btn btn-secondary btn-sm" onClick={() => setShowSettings(true)}>
                設定
              </button>
            )}
            <button className="btn btn-outline btn-sm" onClick={handleLeave}>
              離開房間
            </button>
          </div>
        </div>
      </div>

      <div className="card mb-4">
        <h3 style={{ marginBottom: '16px' }}>玩家列表</h3>
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(160px, 1fr))', gap: '12px' }}>
          {room.players.map((p) => {
            const isPlayerReady = readyPlayers.has(p.id) || p.is_ready;
            const isPlayerHost = p.id === room.host_player_id;
            return (
              <div 
                key={p.id} 
                className="player-area"
                style={{
                  borderColor: isPlayerReady ? 'var(--color-success)' : undefined,
                  borderWidth: isPlayerReady ? '2px' : undefined,
                }}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: '4px', marginBottom: '4px' }}>
                  <p className="player-name" style={{ margin: 0, flex: 1 }}>
                    {p.name}
                    {isPlayerHost && ' 👑'}
                  </p>
                  {isPlayerReady && <span style={{ fontSize: '20px' }}>✓</span>}
                </div>
                <p className="text-muted" style={{ margin: 0 }}>
                  {p.controller === 'ai' ? '🤖 AI' : '👤 真人'} · 座位 {p.seat}
                </p>
                {isPlayerReady && (
                  <p className="text-muted" style={{ margin: 0, fontSize: '12px', color: 'var(--color-success)' }}>
                    已準備
                  </p>
                )}
              </div>
            );
          })}
          {room.players.length === 0 && (
            <div className="player-area" style={{ opacity: 0.5 }}>
              <p className="player-name">等待玩家加入...</p>
            </div>
          )}
        </div>
      </div>

      {isHost && (
        <>
          <div className="card mb-4">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
              <div>
                <h3>加入 AI 玩家</h3>
                <p className="text-muted">
                  {room.player_count >= room.max_players 
                    ? '房間已滿，無法加入更多玩家' 
                    : `還可加入 ${room.max_players - room.player_count} 位 AI 玩家`}
                </p>
              </div>
              <div style={{ display: 'flex', gap: '8px', flexWrap: 'wrap' }}>
                {AI_STRATEGIES.map((s) => (
                  <button
                    key={s.value}
                    className="btn btn-primary btn-sm"
                    onClick={() => handleJoinAi(s.value)}
                    disabled={room.player_count >= room.max_players}
                  >
                    加入 {s.label}
                  </button>
                ))}
              </div>
            </div>
          </div>
          <div className="card mb-4">
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
              <div>
                <h3>開始遊戲</h3>
                <p className="text-muted">
                  {room.player_count < 3 
                    ? `需要至少 3 位玩家才能開始（目前 ${room.player_count} 人）` 
                    : '所有玩家準備後即可開始遊戲'}
                </p>
              </div>
              <button
                  className="btn btn-gold btn-lg"
                  onClick={handleStartGame}
                  disabled={!canStart}
                >
                  開始遊戲
                </button>
            </div>
          </div>
        </>
      )}

      {!isHost && (
        <div className="card mb-4">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
            <div>
              <h3>準備狀態</h3>
              <p className="text-muted">準備好後點擊按鈕</p>
            </div>
            <button
              className={`btn btn-lg ${isReady ? 'btn-secondary' : 'btn-primary'}`}
              onClick={() => handleReady(!isReady)}
            >
              {isReady ? '取消準備' : '準備完成'}
            </button>
          </div>
        </div>
      )}

      {error && (
        <div className="card mb-4" style={{ borderColor: 'var(--color-error)' }}>
          <p style={{ color: 'var(--color-error)' }}>{error}</p>
        </div>
      )}

      {showSettings && settings && (
        <div className="modal-overlay" onClick={() => setShowSettings(false)}>
          <div className="modal" onClick={(e) => e.stopPropagation()}>
            <h3 style={{ marginBottom: '24px' }}>房間設定</h3>
            <div style={{ marginBottom: '16px' }}>
              <label className="label">
                <input
                  type="checkbox"
                  checked={settings.keep_starting_player_on_no_bet}
                  onChange={(e) => setSettings({ ...settings, keep_starting_player_on_no_bet: e.target.checked })}
                />
                無人參戰時保持起始玩家不變
              </label>
            </div>
            <div style={{ marginBottom: '16px' }}>
              <label className="label">平手決勝方式</label>
              <select
                className="input"
                value={settings.final_tiebreaker ?? 'host'}
                onChange={(e) => setSettings({ ...settings, final_tiebreaker: e.target.value as 'host' | 'shared' })}
              >
                <option value="host">房主優先</option>
                <option value="shared">共同勝利</option>
              </select>
            </div>
            <div style={{ marginBottom: '16px' }}>
              <label className="label">
                <input
                  type="checkbox"
                  checked={settings.adjust_pot_at_round_7}
                  onChange={(e) => setSettings({ ...settings, adjust_pot_at_round_7: e.target.checked })}
                />
                第 7 回合自動調整獎池為 2 金幣
              </label>
            </div>
            <div style={{ display: 'flex', gap: '12px', justifyContent: 'flex-end' }}>
              <button className="btn btn-outline" onClick={() => setShowSettings(false)}>取消</button>
              <button className="btn btn-primary" onClick={handleUpdateSettings}>儲存</button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}

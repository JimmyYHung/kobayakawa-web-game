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
    });

    const unsubscribePlayerJoined = wsClient.on('player_joined', (_msg) => {
      setRoom((prev: RoomResponse | null) => (prev ? { ...prev, player_count: prev.player_count + 1 } : null));
    });

    const unsubscribePlayerLeft = wsClient.on('player_left', (_msg) => {
      setRoom((prev: RoomResponse | null) => (prev ? { ...prev, player_count: Math.max(0, prev.player_count - 1) } : null));
      if (_msg.player_id === playerId) {
        clearAuth();
        navigate('/');
      }
    });

    const unsubscribeHostChanged = wsClient.on('host_changed', (msg) => {
      setRoom((prev: RoomResponse | null) => (prev ? { ...prev, host_player_id: msg.new_host_id } : null));
    });

    const unsubscribePlayerReady = wsClient.on('player_ready', (msg) => {
      if (msg.player_id === playerId) {
        setIsReady(msg.ready);
      }
    });

    // Fetch initial room data
    const fetchRoom = async () => {
      try {
        const data = await roomApi.getByCode(roomCode!);
        setRoom(data);
        setSettings(data.settings);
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
    const url = `${window.location.origin}/room/${room.code}`;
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
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(140px, 1fr))', gap: '12px' }}>
          {room.players.map((p) => (
            <div key={p.id} className="player-area">
              <p className="player-name">{p.name}</p>
              <p className="text-muted">{p.controller === 'ai' ? 'AI' : '真人'} · 座位 {p.seat}</p>
            </div>
          ))}
          {room.players.length === 0 && (
            <div className="player-area" style={{ opacity: 0.5 }}>
              <p className="player-name">等待玩家加入...</p>
            </div>
          )}
        </div>
      </div>

      {isHost && (
        <div className="card mb-4">
          <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
            <div>
              <h3>房主控制</h3>
              <p className="text-muted">所有人準備後即可開始遊戲</p>
            </div>
            <button
              className="btn btn-gold btn-lg"
              onClick={handleStartGame}
              disabled={room.player_count < 3}
            >
              開始遊戲
            </button>
            <div style={{ display: 'flex', gap: '8px' }}>
              {AI_STRATEGIES.map((s) => (
                <button
                  key={s.value}
                  className="btn btn-outline btn-sm"
                  onClick={() => handleJoinAi(s.value)}
                  disabled={room.player_count >= room.max_players}
                >
                  加入 {s.label}
                </button>
              ))}
            </div>
          </div>
        </div>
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

import { useState } from 'react';
import { useNavigate, useParams } from 'react-router-dom';
import { roomApi } from '../api/client';
import { useAuthStore } from '../state/authStore';

export default function JoinByCode() {
  const { roomCode } = useParams<{ roomCode: string }>();
  const navigate = useNavigate();
  const setAuth = useAuthStore((state) => state.setAuth);
  const [name, setName] = useState('');
  const [joining, setJoining] = useState(false);
  const [error, setError] = useState<string | null>(null);

  const code = (roomCode ?? '').toUpperCase();

  const handleJoin = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);

    const trimmed = name.trim();
    if (!trimmed) {
      setError('請輸入暱稱');
      return;
    }
    if (trimmed.length > 20) {
      setError('暱稱最多 20 個字元');
      return;
    }
    if (!code) {
      setError('缺少房間代碼');
      return;
    }

    setJoining(true);
    try {
      const response = await roomApi.joinByCode(code, trimmed);
      setAuth({
        id: response.player_id,
        name: trimmed,
        seat: response.seat,
        roomId: response.room.id,
        token: response.token,
      });
      navigate(`/room/${response.room.code}`);
    } catch (err) {
      setError(err instanceof Error ? err.message : '加入房間失敗');
    } finally {
      setJoining(false);
    }
  };

  return (
    <div className="landing">
      <button className="btn btn-outline btn-sm landing-back" onClick={() => navigate('/')}>
        ← 返回遊戲選單
      </button>
      <h1 className="landing-title">加入房間</h1>
      <p className="landing-subtitle">房間代碼：{code || '—'}</p>

      {error && (
        <div className="card" style={{ maxWidth: '400px', marginBottom: '24px', borderColor: 'var(--color-error)' }}>
          <p style={{ color: 'var(--color-error)' }}>{error}</p>
        </div>
      )}

      <div className="card" style={{ maxWidth: '400px', width: '100%' }}>
        <form onSubmit={handleJoin} noValidate>
          <div style={{ marginBottom: '16px' }}>
            <label className="label" htmlFor="joinName">您的暱稱</label>
            <input
              id="joinName"
              type="text"
              className="input"
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="輸入您的暱稱"
              required
              maxLength={20}
              disabled={joining}
            />
          </div>
          <button type="submit" className="btn btn-primary btn-lg w-full" disabled={joining || !name.trim()}>
            {joining ? '加入中...' : '加入房間'}
          </button>
        </form>
      </div>
    </div>
  );
}
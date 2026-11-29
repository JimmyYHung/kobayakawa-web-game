import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { roomApi } from '../api/client';
import { useAuthStore } from '../state/authStore';

export default function Landing() {
  const navigate = useNavigate();
  const setAuth = useAuthStore((state) => state.setAuth);
  const [hostName, setHostName] = useState('');
  const [joinCode, setJoinCode] = useState('');
  const [joinName, setJoinName] = useState('');
  const [maxPlayers, setMaxPlayers] = useState(4);
  const [creating, setCreating] = useState(false);
  const [joining, setJoining] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<'create' | 'join'>('create');

  const handleCreateRoom = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setCreating(true);

    const name = hostName.trim();

    if (!name) {
      setError('請輸入暱稱');
      setCreating(false);
      return;
    }
    if (name.length > 20) {
      setError('暱稱最多 20 個字元');
      setCreating(false);
      return;
    }

    try {
      const response = await roomApi.create({
        host_name: name,
        max_players: maxPlayers,
      });

      setAuth({
        id: response.player_id,
        name: hostName.trim(),
        seat: 1,
        roomId: response.room.id,
        token: response.token,
      });

      navigate(`/room/${response.room.code}`);
    } catch (err) {
      setError(err instanceof Error ? err.message : '建立房間失敗');
    } finally {
      setCreating(false);
    }
  };

  const handleJoinRoom = async (e: React.FormEvent) => {
    e.preventDefault();
    setError(null);
    setJoining(true);

    const name = joinName.trim();
    const code = joinCode.trim().toUpperCase();

    if (!name) {
      setError('請輸入暱稱');
      setJoining(false);
      return;
    }
    if (name.length > 20) {
      setError('暱稱最多 20 個字元');
      setJoining(false);
      return;
    }
    if (!code) {
      setError('請輸入房間代碼');
      setJoining(false);
      return;
    }

    try {
      const response = await roomApi.joinByCode(code, name);

      setAuth({
        id: response.player_id,
        name: joinName.trim(),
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
      <h1 className="landing-title">小早川</h1>
      <p className="landing-subtitle">Kobayakawa - 策略心理博弈卡牌遊戲</p>

      <div className="landing-actions">
        <button
          className={`btn btn-lg ${activeTab === 'create' ? 'btn-primary' : 'btn-outline'}`}
          onClick={() => setActiveTab('create')}
        >
          建立房間
        </button>
        <button
          className={`btn btn-lg ${activeTab === 'join' ? 'btn-primary' : 'btn-outline'}`}
          onClick={() => setActiveTab('join')}
        >
          加入房間
        </button>
      </div>

      {error && (
        <div className="card" style={{ maxWidth: '400px', marginBottom: '24px', borderColor: 'var(--color-error)' }}>
          <p style={{ color: 'var(--color-error)' }}>{error}</p>
        </div>
      )}

      <div className="card" style={{ maxWidth: '400px', width: '100%' }}>
        {activeTab === 'create' ? (
          <form onSubmit={handleCreateRoom} noValidate>
            <div style={{ marginBottom: '16px' }}>
              <label className="label" htmlFor="hostName">您的暱稱</label>
              <input
                id="hostName"
                type="text"
                className="input"
                value={hostName}
                onChange={(e) => setHostName(e.target.value)}
                placeholder="輸入您的暱稱"
                required
                maxLength={20}
                disabled={creating}
              />
            </div>
            <div style={{ marginBottom: '16px' }}>
              <label className="label" htmlFor="maxPlayers">最大玩家數</label>
              <select
                id="maxPlayers"
                className="input"
                value={maxPlayers}
                onChange={(e) => setMaxPlayers(Number(e.target.value))}
                disabled={creating}
              >
                <option value={3}>3 人</option>
                <option value={4}>4 人</option>
                <option value={5}>5 人</option>
                <option value={6}>6 人</option>
              </select>
            </div>
            <button type="submit" className="btn btn-primary btn-lg w-full" disabled={creating || !hostName.trim()}>
              {creating ? '建立中...' : '建立房間'}
            </button>
          </form>
        ) : (
          <form onSubmit={handleJoinRoom} noValidate>
            <div style={{ marginBottom: '16px' }}>
              <label className="label" htmlFor="joinName">您的暱稱</label>
              <input
                id="joinName"
                type="text"
                className="input"
                value={joinName}
                onChange={(e) => setJoinName(e.target.value)}
                placeholder="輸入您的暱稱"
                required
                maxLength={20}
                disabled={joining}
              />
            </div>
            <div style={{ marginBottom: '16px' }}>
              <label className="label" htmlFor="joinCode">房間代碼</label>
              <input
                id="joinCode"
                type="text"
                className="input"
                value={joinCode}
                onChange={(e) => setJoinCode(e.target.value.toUpperCase())}
                placeholder="例如：ABC123"
                required
                maxLength={8}
                style={{ textTransform: 'uppercase', letterSpacing: '2px' }}
                disabled={joining}
              />
            </div>
            <button type="submit" className="btn btn-primary btn-lg w-full" disabled={joining || !joinName.trim() || !joinCode.trim()}>
              {joining ? '加入中...' : '加入房間'}
            </button>
          </form>
        )}
      </div>

      <div className="landing-rules">
        <h2>遊戲規則</h2>
        <h3>基本規則</h3>
        <ul>
          <li>3-6 名玩家，每人初始 4 枚金幣</li>
          <li>中央獎池初始 8 枚金幣</li>
          <li>1-21 號碼牌各一張，共 21 張</li>
          <li>每人發 1 張暗牌，翻開 1 張作為「小早川」</li>
        </ul>

        <h3>回合流程</h3>
        <ul>
          <li><strong>行動階段</strong>：輪到您時，選擇「抽牌並棄牌」或「更換小早川」</li>
          <li><strong>下注階段</strong>：所有人同時決定「參戰」投入 1 金幣，或「棄權」</li>
          <li><strong>翻牌結算</strong>：參戰者公開手牌，最小牌獲得小早川加成，最大有效值獲勝</li>
          <li>贏家獲得所有下注金幣 + 獎池 1 枚獎勵金幣</li>
        </ul>

        <h3>特殊規則</h3>
        <ul>
          <li>第 7 回合：下注成本 2 金幣，獎勵 2 金幣，獎池固定 2 金幣</li>
          <li>金幣為 0 時不可參戰（第 7 回合若只有 1 金幣仍可參戰）</li>
          <li>無人參戰時獎池累積到下一回合</li>
          <li>牌庫耗盡時將公開棄牌洗回重組</li>
        </ul>

        <h3>勝利條件</h3>
        <ul>
          <li>7 回合結束後，金幣最多者獲勝</li>
          <li>平手依序比較：最後回合獲勝者 &gt; 累積獲勝回合數 &gt; 房主優先</li>
        </ul>
      </div>
    </div>
  );
}

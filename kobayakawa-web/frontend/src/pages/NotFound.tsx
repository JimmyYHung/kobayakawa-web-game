import { Link, useLocation } from 'react-router-dom';

export default function NotFound() {
  const location = useLocation();

  return (
    <div className="landing">
      <h1 className="landing-title" style={{ fontSize: '80px', marginBottom: '8px' }}>404</h1>
      <p className="landing-subtitle">找不到頁面：{location.pathname}</p>
      <Link to="/" className="btn btn-primary btn-lg mt-4">
        返回首頁
      </Link>
    </div>
  );
}
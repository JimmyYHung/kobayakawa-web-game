import { describe, expect, it, vi, beforeEach, afterEach } from 'vitest';
import { roomApi, gameApi, ApiError } from './client';

// 前端 CI 禁止 inline cast (ts-no-inline-cast-access)，避免 any；此處只需 fetchMock 型別
type FetchMock = ReturnType<typeof vi.fn>;

let fetchMock: FetchMock;

beforeEach(() => {
  fetchMock = vi.fn();
  // @ts-expect-error 測試專用 mock 全域 fetch
  globalThis.fetch = fetchMock;
});

afterEach(() => {
  vi.restoreAllMocks();
});

function mockFetchResponse(status: number, body: unknown, ok?: boolean): Response {
  const response = {
    status,
    ok: ok ?? (status >= 200 && status < 300),
    json: vi.fn().mockResolvedValue(body),
  } as unknown as Response;
  fetchMock.mockResolvedValue(response);
  return response as Response;
}

function lastRequest(): { url: string; init: RequestInit } {
  const [url, init] = fetchMock.mock.calls[0];
  return { url: url as string, init: init as RequestInit };
}

describe('api/client roomApi', () => {
  it('create 發 POST 並回傳 envelope data', async () => {
    mockFetchResponse(201, {
      ok: true,
      data: { room: { id: 'r1' }, player_id: 'p1', token: 'tok' },
    });

    const result = await roomApi.create({ host_name: 'Alice', max_players: 4 });

    expect(result).toEqual({ room: { id: 'r1' }, player_id: 'p1', token: 'tok' });
    const { url, init } = lastRequest();
    expect(url).toBe('/api/api/rooms');
    expect(init.method).toBe('POST');
    expect(JSON.parse(init.body as string)).toEqual({ host_name: 'Alice', max_players: 4 });
  });

  it('get 發 GET 並回傳 envelope data', async () => {
    mockFetchResponse(200, { ok: true, data: { id: 'r1', code: 'ABCD' } });

    const result = await roomApi.get('r1');

    expect(result).toEqual({ id: 'r1', code: 'ABCD' });
    const { url, init } = lastRequest();
    expect(url).toBe('/api/api/rooms/r1');
    expect(init.method).toBeUndefined();
  });

  it('get 404 應拋出 ApiError', async () => {
    mockFetchResponse(404, {
      ok: false,
      error: { code: 'ROOM_NOT_FOUND', message: '房間不存在' },
    });

    await expect(roomApi.get('r1')).rejects.toMatchObject(
      new ApiError('ROOM_NOT_FOUND', '房間不存在')
    );
  });

  it('join 發 POST 帶 body 與 headers', async () => {
    mockFetchResponse(200, {
      ok: true,
      data: { room: {}, player_id: 'p1', seat: 1, token: 'tok' },
    });

    await roomApi.join('r1', 'Bob');

    const { url, init } = lastRequest();
    expect(url).toBe('/api/api/rooms/r1/join');
    expect(init.method).toBe('POST');
    const headers = new Headers(init.headers as HeadersInit);
    expect(JSON.parse(init.body as string)).toEqual({ player_name: 'Bob' });
    expect(headers.get('X-Player-Id')).toBeNull();
  });
});

describe('api/client gameApi', () => {
  it('action 發 POST 帶 X-Player-Id 與 action payload', async () => {
    mockFetchResponse(200, { ok: true, data: { events: [] } });

    await gameApi.action('g1', 'p1', {
      request_id: 'req-1',
      action: { type: 'draw_and_discard', keep: null },
    });

    const { url, init } = lastRequest();
    expect(url).toBe('/api/api/games/g1/action');
    expect(init.method).toBe('POST');
    const headers = new Headers(init.headers as HeadersInit);
    expect(headers.get('X-Player-Id')).toBe('p1');
    expect(JSON.parse(init.body as string)).toEqual({
      request_id: 'req-1',
      action: { type: 'draw_and_discard', keep: null },
    });
  });

  it('bet 400 應拋出 ApiError 並帶 details', async () => {
    mockFetchResponse(400, {
      ok: false,
      error: { code: 'ALREADY_BET', message: '已下注', details: { decision: 'fight' } },
    });

    await expect(
      gameApi.bet('g1', 'p1', { request_id: 'req-1', decision: 'fight' })
    ).rejects.toMatchObject(
      new ApiError('ALREADY_BET', '已下注', { decision: 'fight' })
    );
  });

  it('getState 發 GET 帶 X-Player-Id header', async () => {
    mockFetchResponse(200, { ok: true, data: { game_id: 'g1', phase: 'lobby' } });

    await gameApi.getState('g1', 'p1');

    const { url, init } = lastRequest();
    expect(url).toBe('/api/api/games/g1/state');
    expect(init.method).toBeUndefined();
    const headers = new Headers(init.headers as HeadersInit);
    expect(headers.get('X-Player-Id')).toBe('p1');
  });
});

describe('ApiError', () => {
  it('應具備 code、message、details 與 name', () => {
    const err = new ApiError('CODE_1', '訊息', { foo: 'bar' });
    expect(err.code).toBe('CODE_1');
    expect(err.message).toBe('訊息');
    expect(err.name).toBe('ApiError');
    expect(err.details).toEqual({ foo: 'bar' });
  });
});

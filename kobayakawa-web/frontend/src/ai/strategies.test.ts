import { describe, expect, it } from 'vitest';
import { HeuristicStrategy, RandomStrategy } from './strategies';
import type { GameStateSnapshot, LegalAction, LegalBet } from './types';

const baseSnap = (): GameStateSnapshot => ({
  game_id: 'g1',
  phase: 'action',
  round: 1,
  kobayakawa: SomeOrNull(5),
  pot: 0,
  is_betting: false,
  current_bettor: null,
  bets: [],
  self_player_id: 'p1',
  self_hand: SomeOrNull(3),
  self_pending_draw: SomeOrNull(9),
  self_bet: null,
  self_coins: 4,
  players: [],
});

function SomeOrNull(v: number | null): number | null {
  return v;
}

function snapBetting(hand: number | null): GameStateSnapshot {
  return {
    ...baseSnap(),
    phase: 'betting',
    is_betting: true,
    current_bettor: SomeOrNull('p2'),
    self_hand: hand,
    self_pending_draw: null,
  };
}

describe('HeuristicStrategy', () => {
  const s = new HeuristicStrategy();

  it('name', () => {
    expect(s.name()).toBe('heuristic');
  });

  it('keeps higher drawn card', () => {
    const snap = baseSnap();
    snap.self_hand = SomeOrNull(3);
    snap.self_pending_draw = SomeOrNull(9);
    expect(
      s.chooseAction(snap, [
        'draw_and_discard_keep_hand',
        'draw_and_discard_keep_drawn',
      ] as LegalAction[])
    ).toBe('draw_and_discard_keep_drawn');
  });

  it('keeps hand when higher', () => {
    const snap = baseSnap();
    snap.self_hand = SomeOrNull(9);
    snap.self_pending_draw = SomeOrNull(3);
    expect(
      s.chooseAction(snap, [
        'draw_and_discard_keep_hand',
        'draw_and_discard_keep_drawn',
      ] as LegalAction[])
    ).toBe('draw_and_discard_keep_hand');
  });

  it('replaces low kobayakawa', () => {
    const snap = baseSnap();
    snap.kobayakawa = SomeOrNull(2);
    snap.self_pending_draw = null;
    expect(
      s.chooseAction(snap, ['replace_kobayakawa', 'draw_and_discard_first'] as LegalAction[])
    ).toBe('replace_kobayakawa');
  });

  it('bets fight on high hand', () => {
    const snap = snapBetting(SomeOrNull(9));
    expect(s.chooseBet(snap, ['fight', 'pass'] as LegalBet[])).toBe('fight');
  });

  it('passes on low hand', () => {
    const snap = snapBetting(SomeOrNull(3));
    expect(s.chooseBet(snap, ['fight', 'pass'] as LegalBet[])).toBe('pass');
  });
});

describe('RandomStrategy', () => {
  const s = new RandomStrategy(42);

  it('name', () => {
    expect(s.name()).toBe('random');
  });

  it('picks a legal action', () => {
    const snap = baseSnap();
    const legal = ['draw_and_discard_first', 'replace_kobayakawa'] as LegalAction[];
    expect(legal).toContain(s.chooseAction(snap, legal));
  });

  it('picks a legal bet', () => {
    const snap = snapBetting(SomeOrNull(3));
    const legal = ['fight', 'pass'] as LegalBet[];
    expect(legal).toContain(s.chooseBet(snap, legal));
  });

  it('deterministic with same seed', () => {
    const a = new RandomStrategy(7);
    const b = new RandomStrategy(7);
    const snap = baseSnap();
    const legal = ['draw_and_discard_first', 'replace_kobayakawa'] as LegalAction[];
    expect(a.chooseAction(snap, legal)).toBe(b.chooseAction(snap, legal));
  });
});

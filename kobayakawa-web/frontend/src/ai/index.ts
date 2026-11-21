/**
 * AI 決策層公開介面。
 *
 * - GameStateSnapshot / LegalAction / LegalBet / AiStrategy / AiDecision：
 *   純策略契約（見 types.ts）。
 * - HeuristicStrategy / RandomStrategy：內建可替換策略。
 * - setAiDebug / isAiDebugEnabled / aiDebug：可觀測性（見 debug.ts）。
 * - scheduleAi / cancelAi / cancelAllAi / scheduledCount：綁定遊戲生命週期的
 *   非同步排程（見 scheduler.ts）。
 */

export type {
  GameStateSnapshot,
  LegalAction,
  LegalBet,
  AiDecision,
  AiStrategy,
  AiPlayerView,
} from './types';
export { HeuristicStrategy, RandomStrategy } from './strategies';
export { setAiDebug, isAiDebugEnabled, aiDebug } from './debug';
export { scheduleAi, cancelAi, cancelAllAi, scheduledCount } from './scheduler';

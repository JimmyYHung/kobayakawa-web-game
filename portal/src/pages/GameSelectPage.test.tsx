import { describe, expect, it } from 'vitest';
import { render, screen } from '@testing-library/react';
import { MemoryRouter } from 'react-router-dom';
import GameSelectPage from './GameSelectPage';

describe('GameSelectPage', () => {
  it('renders the 小早川 card title', () => {
    render(
      <MemoryRouter initialEntries={['/']}>
        <GameSelectPage />
      </MemoryRouter>
    );

    expect(screen.getByText('小早川')).toBeInTheDocument();
  });
});
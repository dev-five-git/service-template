import { describe, expect, it } from 'bun:test'
import { render, screen } from 'bun-test-env-dom'

import HomePage from '@/app/page'

describe('HomePage', () => {
  it('renders', () => {
    render(<HomePage />)
    expect(screen.getByText('HomePage')).toBeTruthy()
  })
})

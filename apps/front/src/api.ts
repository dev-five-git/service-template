import { createApi } from '@devup-api/fetch'

export const api = createApi({
  baseUrl: process.env.NEXT_PUBLIC_API_URL || 'http://localhost:8000',
})

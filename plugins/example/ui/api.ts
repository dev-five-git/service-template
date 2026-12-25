import { queryOptions } from '@tanstack/react-query'

import { requestTo } from '@/components/entry/request'

export interface Status {
  connection: 'unreachable' | 'working' | 'wrongKey'
  /** Unknown without a connection. */
  database: boolean | null
}

const request = requestTo('/api/example')

export const statusQuery = queryOptions({
  queryFn: () => request<Status>(''),
  queryKey: ['example', 'status'],
  staleTime: 0,
})

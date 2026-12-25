import type { Status } from './api'

export const TEXT = {
  en: {
    again: 'Check again',
    connection: {
      unreachable: 'No answer',
      working: 'Working',
      wrongKey: 'Not accepted',
    } satisfies Record<Status['connection'], string>,
    database: 'Database',
    failed: 'The status could not be loaded.',
    help: {
      unreachable: 'Check that the API runs, and API_URL of the admin.',
      wrongKey:
        'ADMIN_API_KEY of the admin and of the API have to be the same.',
    },
    loading: 'Checking',
    noAnswer: 'No answer',
    note: 'Whether the service and its database answer right now.',
    service: 'Service',
    title: 'Service status',
    unknown: 'Unknown',
    working: 'Working',
  },
  ko: {
    again: '다시 확인',
    connection: {
      unreachable: '응답 없음',
      working: '정상',
      wrongKey: '연결 거부',
    } satisfies Record<Status['connection'], string>,
    database: '데이터베이스',
    failed: '상태를 불러오지 못했습니다.',
    help: {
      unreachable: 'API가 켜져 있는지, 관리자의 API_URL이 맞는지 확인하세요.',
      wrongKey: '관리자와 API의 ADMIN_API_KEY가 같은지 확인하세요.',
    },
    loading: '확인하는 중',
    noAnswer: '응답 없음',
    note: '서비스와 데이터베이스가 지금 응답하는지 보여 줍니다.',
    service: '서비스',
    title: '서비스 상태',
    unknown: '알 수 없음',
    working: '정상',
  },
}

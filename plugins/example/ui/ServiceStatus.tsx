'use client'

import { Flex, Text } from '@devup-ui/react'
import { ArrowClockwiseIcon } from '@phosphor-icons/react/dist/ssr/ArrowClockwise'
import { useQuery } from '@tanstack/react-query'

import { Badge } from '@/components/common/Badge'
import { Card } from '@/components/common/Card'
import { InfoRow, InfoTable } from '@/components/common/InfoTable'
import { Skeleton } from '@/components/common/Skeleton'
import { PageAction, PageBody } from '@/components/layout/PageBody'
import { useLocale } from '@/lib/locale'

import { statusQuery } from './api'
import { TEXT } from './example-text'

export function ServiceStatus() {
  const text = TEXT[useLocale()]
  const { data, isError, isFetching, refetch } = useQuery(statusQuery)
  const connection = data?.connection
  const help =
    connection && connection !== 'working' ? text.help[connection] : undefined

  return (
    <PageBody
      action={
        <PageAction
          icon={<ArrowClockwiseIcon aria-hidden="true" size={16} />}
          label={isFetching ? text.loading : text.again}
          onClick={() => void refetch()}
        />
      }
      narrow
      note={text.note}
      title={text.title}
    >
      <Card>
        {isError ? (
          <Text color="$error" role="alert" typography="body">
            {text.failed}
          </Text>
        ) : (
          <InfoTable>
            <InfoRow label={text.service}>
              {connection ? (
                <Flex alignItems="center" flexWrap="wrap" gap="8px">
                  <Badge tone={connection === 'working' ? 'success' : 'error'}>
                    {text.connection[connection]}
                  </Badge>
                  {help && (
                    <Text
                      color="$caption"
                      typography="caption"
                      wordBreak="keep-all"
                    >
                      {help}
                    </Text>
                  )}
                </Flex>
              ) : (
                <Skeleton height="24px" width="56px" />
              )}
            </InfoRow>
            <InfoRow label={text.database}>
              {data ? (
                <Badge
                  tone={
                    data.database === null
                      ? 'neutral'
                      : data.database
                        ? 'success'
                        : 'error'
                  }
                >
                  {data.database === null
                    ? text.unknown
                    : data.database
                      ? text.working
                      : text.noAnswer}
                </Badge>
              ) : (
                <Skeleton height="24px" width="56px" />
              )}
            </InfoRow>
          </InfoTable>
        )}
      </Card>
    </PageBody>
  )
}

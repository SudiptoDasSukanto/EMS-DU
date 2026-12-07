'use client';
import { OperationDetail } from '@/components/views/dept';

export default function Page({ params }: { params: any }) {
  return <OperationDetail id={params.id} />;
}

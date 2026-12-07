'use client';
import { FlowDetail } from '@/components/views/common';

export default function Page({ params }: { params: any }) {
  return <FlowDetail id={params.id} />;
}

'use client';
import { DeptCommittee } from '@/components/views/dept';

export default function Page({ params }: { params: any }) {
  return <DeptCommittee id={params.id} />;
}

'use client';
import { ScriptEntry } from '@/components/views/teacher';

export default function Page({ params }: { params: any }) {
  return <ScriptEntry id={params.id} />;
}

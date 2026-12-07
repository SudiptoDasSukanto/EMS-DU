'use client';
import { StudentResult } from '@/components/views/hall-student';

export default function Page({ params }: { params: any }) {
  return <StudentResult id={params.id} />;
}

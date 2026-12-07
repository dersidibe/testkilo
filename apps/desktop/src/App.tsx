import { Routes, Route, Navigate } from 'react-router-dom';
import { Sidebar } from '@/components/layout/sidebar';
import { Header } from '@/components/layout/header';
import { Dashboard } from '@/pages/dashboard';
import { Workspaces } from '@/pages/workspaces';
import { Projects } from '@/pages/projects';
import { Tasks } from '@/pages/tasks';
import { Knowledge } from '@/pages/knowledge';
import { Documents } from '@/pages/documents';
import { Agents } from '@/pages/agents';
import { Workflows } from '@/pages/workflows';
import { Integrations } from '@/pages/integrations';
import { Settings } from '@/pages/settings';
import { Activity } from '@/pages/activity';
import { Calendar } from '@/pages/calendar';
import { Inbox } from '@/pages/inbox';
import { Search } from '@/pages/search';
import { LoadingScreen } from '@/components/ui/loading-screen';

export function App() {
  return (
    <div className="h-screen w-screen flex overflow-hidden bg-background">
      <Sidebar />
      <div className="flex-1 flex flex-col overflow-hidden">
        <Header />
        <main className="flex-1 overflow-auto p-4 md:p-6">
          <Routes>
            <Route path="/" element={<Navigate to="/dashboard" replace />} />
            <Route path="/dashboard" element={<Dashboard />} />
            <Route path="/inbox" element={<Inbox />} />
            <Route path="/workspaces" element={<Workspaces />} />
            <Route path="/projects" element={<Projects />} />
            <Route path="/tasks" element={<Tasks />} />
            <Route path="/calendar" element={<Calendar />} />
            <Route path="/knowledge" element={<Knowledge />} />
            <Route path="/documents" element={<Documents />} />
            <Route path="/agents" element={<Agents />} />
            <Route path="/workflows" element={<Workflows />} />
            <Route path="/integrations" element={<Integrations />} />
            <Route path="/activity" element={<Activity />} />
            <Route path="/search" element={<Search />} />
            <Route path="/settings" element={<Settings />} />
            <Route path="*" element={<Navigate to="/dashboard" replace />} />
          </Routes>
        </main>
      </div>
      <LoadingScreen />
    </div>
  );
}
'use client';

import {
  LayoutDashboard,
  FolderKanban,
  ListTodo,
  Calendar,
  BookOpen,
  FileText,
  Bot,
  GitBranch,
  TrendingUp,
  Target,
  Clock,
  AlertTriangle,
} from 'lucide-react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { cn } from '@/utils/cn';

const stats = [
  { name: 'Active Projects', value: '12', change: '+2', icon: FolderKanban, color: 'text-blue-500' },
  { name: 'Tasks This Week', value: '47', change: '+5', icon: ListTodo, color: 'text-green-500' },
  { name: 'Completed Today', value: '8', change: '+3', icon: Target, color: 'text-purple-500' },
  { name: 'Overdue', value: '3', change: '-1', icon: AlertTriangle, color: 'text-red-500' },
];

const quickActions = [
  { name: 'New Project', href: '/projects/new', icon: FolderKanban },
  { name: 'New Task', href: '/tasks/new', icon: ListTodo },
  { name: 'New Document', href: '/documents/new', icon: FileText },
  { name: 'New Agent', href: '/agents/new', icon: Bot },
];

const recentActivity = [
  { type: 'task', title: 'Completed "API Design"', time: '2 hours ago', project: 'Backend Refactor' },
  { type: 'document', title: 'Updated "Architecture Decisions"', time: '4 hours ago', project: 'System Design' },
  { type: 'project', title: 'Created project "Mobile App v2"', time: 'Yesterday', project: '' },
  { type: 'agent', title: 'Agent "Code Reviewer" completed', time: 'Yesterday', project: 'CI/CD Pipeline' },
];

export function Dashboard() {
  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight">Dashboard</h1>
          <p className="text-muted-foreground">Welcome back! Here's what's happening.</p>
        </div>
        <div className="flex gap-2">
          <Button variant="outline" size="sm">Export</Button>
          <Button size="sm">New Project</Button>
        </div>
      </div>

      {/* Stats Grid */}
      <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-4">
        {stats.map((stat) => (
          <Card key={stat.name}>
            <CardHeader className="flex flex-row items-center justify-between space-y-0 pb-2">
              <CardTitle className="text-sm font-medium text-muted-foreground">
                {stat.name}
              </CardTitle>
              <stat.icon className={cn('h-4 w-4', stat.color)} aria-hidden="true" />
            </CardHeader>
            <CardContent>
              <div className="text-2xl font-bold">{stat.value}</div>
              <p className="text-xs text-muted-foreground">{stat.change} from last week</p>
            </CardContent>
          </Card>
        ))}
      </div>

      {/* Main Content */}
      <div className="grid gap-6 lg:grid-cols-3">
        {/* Quick Actions */}
        <Card className="lg:col-span-1">
          <CardHeader>
            <CardTitle className="flex items-center gap-2">
              <TrendingUp className="h-5 w-5" />
              Quick Actions
            </CardTitle>
          </CardHeader>
          <CardContent className="space-y-2">
            {quickActions.map((action) => (
              <Button
                key={action.name}
                variant="outline"
                className="w-full justify-start gap-3"
                asChild
              >
                <a href={action.href}>
                  <action.icon className="h-4 w-4" />
                  {action.name}
                </a>
              </Button>
            ))}
          </CardContent>
        </Card>

        {/* Recent Activity */}
        <Card className="lg:col-span-2">
          <CardHeader>
            <div className="flex items-center justify-between">
              <CardTitle className="flex items-center gap-2">
                <Clock className="h-5 w-5" />
                Recent Activity
              </CardTitle>
              <Button variant="ghost" size="sm" asChild>
                <a href="/activity">View all</a>
              </Button>
            </div>
          </CardHeader>
          <CardContent>
            <div className="space-y-4">
              {recentActivity.map((activity, index) => (
                <div
                  key={index}
                  className="flex items-start gap-4 p-3 rounded-lg hover:bg-accent/50 transition-colors"
                >
                  <div
                    className={cn(
                      'h-10 w-10 rounded-lg flex items-center justify-center flex-shrink-0',
                      activity.type === 'task' && 'bg-blue-100 text-blue-600 dark:bg-blue-900/30 dark:text-blue-400',
                      activity.type === 'document' && 'bg-green-100 text-green-600 dark:bg-green-900/30 dark:text-green-400',
                      activity.type === 'project' && 'bg-purple-100 text-purple-600 dark:bg-purple-900/30 dark:text-purple-400',
                      activity.type === 'agent' && 'bg-orange-100 text-orange-600 dark:bg-orange-900/30 dark:text-orange-400'
                    )}
                  >
                    {activity.type === 'task' && <ListTodo className="h-5 w-5" />}
                    {activity.type === 'document' && <FileText className="h-5 w-5" />}
                    {activity.type === 'project' && <FolderKanban className="h-5 w-5" />}
                    {activity.type === 'agent' && <Bot className="h-5 w-5" />}
                  </div>
                  <div className="flex-1 min-w-0">
                    <p className="font-medium">{activity.title}</p>
                    {activity.project && (
                      <p className="text-sm text-muted-foreground">{activity.project}</p>
                    )}
                    <p className="text-xs text-muted-foreground">{activity.time}</p>
                  </div>
                </div>
              ))}
            </div>
          </CardContent>
        </Card>
      </div>

      {/* Upcoming Deadlines */}
      <Card>
        <CardHeader>
          <CardTitle className="flex items-center gap-2">
            <Calendar className="h-5 w-5" />
            Upcoming Deadlines
          </CardTitle>
        </CardHeader>
        <CardContent>
          <div className="space-y-3">
            {[
              { title: 'API Documentation', due: 'Today', priority: 'high' },
              { title: 'Sprint Review Meeting', due: 'Tomorrow', priority: 'medium' },
              { title: 'Database Migration', due: 'In 3 days', priority: 'high' },
              { title: 'Security Audit', due: 'In 1 week', priority: 'medium' },
            ].map((item, index) => (
              <div
                key={index}
                className="flex items-center justify-between p-3 rounded-lg border"
              >
                <div className="flex items-center gap-3">
                  <div
                    className={cn(
                      'h-2 w-2 rounded-full',
                      item.priority === 'high' && 'bg-red-500',
                      item.priority === 'medium' && 'bg-yellow-500',
                      item.priority === 'low' && 'bg-green-500'
                    )}
                  />
                  <div>
                    <p className="font-medium">{item.title}</p>
                    <p className="text-sm text-muted-foreground">Due {item.due}</p>
                  </div>
                </div>
                <span
                  className={cn(
                    'px-2 py-1 text-xs rounded-full',
                    item.priority === 'high' && 'bg-red-100 text-red-700 dark:bg-red-900/30 dark:text-red-400',
                    item.priority === 'medium' && 'bg-yellow-100 text-yellow-700 dark:bg-yellow-900/30 dark:text-yellow-400',
                    item.priority === 'low' && 'bg-green-100 text-green-700 dark:bg-green-900/30 dark:text-green-400'
                  )}
                >
                  {item.priority}
                </span>
              </div>
            ))}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
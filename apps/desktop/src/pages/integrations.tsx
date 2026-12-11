'use client';

import { Plug, Plus, Search, Filter, CheckCircle, XCircle, AlertCircle, Loader2, Github, Gitlab, Slack, Mail, Database, Globe } from 'lucide-react';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select';
import { cn } from '@/utils/cn';

export function Integrations() {
  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-3xl font-bold tracking-tight flex items-center gap-2">
            <Plug className="h-8 w-8" />
            Integrations
          </h1>
          <p className="text-muted-foreground">Connect your favorite tools and services</p>
        </div>
        <Button>
          <Plus className="h-4 w-4 mr-2" />
          Add Integration
        </Button>
      </div>

      <Card>
        <CardHeader>
          <div className="flex flex-wrap items-center justify-between gap-4">
            <CardTitle>Configured Integrations</CardTitle>
            <div className="flex items-center gap-2">
              <Input placeholder="Search integrations..." className="w-64" />
              <Select>
                <SelectTrigger className="w-[150px]"><SelectValue placeholder="All" /></SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">All</SelectItem>
                  <SelectItem value="connected">Connected</SelectItem>
                  <SelectItem value="disconnected">Disconnected</SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>
        </CardHeader>
        <CardContent>
          <div className="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
            {[
              { name: 'GitHub', icon: Github, category: 'Version Control', status: 'connected', lastSync: '2 min ago' },
              { name: 'GitLab', icon: Gitlab, category: 'Version Control', status: 'connected', lastSync: '1 hour ago' },
              { name: 'Slack', icon: Slack, category: 'Communication', status: 'connected', lastSync: '5 min ago' },
              { name: 'Email (IMAP)', icon: Mail, category: 'Email', status: 'disconnected', lastSync: 'Never' },
              { name: 'PostgreSQL', icon: Database, category: 'Database', status: 'connected', lastSync: '10 min ago' },
              { name: 'REST API', icon: Globe, category: 'Custom', status: 'error', lastSync: '1 day ago' },
            ].map((integration, index) => (
              <Card key={index}>
                <CardContent className="p-6">
                  <div className="flex items-start justify-between">
                    <div className="flex items-center gap-3">
                      <div className="h-12 w-12 rounded-xl bg-primary/10 flex items-center justify-center">
                        <integration.icon className="h-6 w-6 text-primary" />
                      </div>
                      <div>
                        <h3 className="font-semibold text-lg">{integration.name}</h3>
                        <p className="text-sm text-muted-foreground">{integration.category}</p>
                      </div>
                    </div>
                    <span className={cn(
                      'px-2 py-1 text-xs rounded-full flex items-center gap-1',
                      integration.status === 'connected' && 'bg-green-100 text-green-700',
                      integration.status === 'disconnected' && 'bg-gray-100 text-gray-700',
                      integration.status === 'error' && 'bg-red-100 text-red-700',
                    )}>
                      {integration.status === 'connected' && <CheckCircle className="h-3 w-3" />}
                      {integration.status === 'disconnected' && <XCircle className="h-3 w-3" />}
                      {integration.status === 'error' && <AlertCircle className="h-3 w-3" />}
                      {integration.status === 'connecting' && <Loader2 className="h-3 w-3 animate-spin" />}
                      {integration.status.charAt(0).toUpperCase() + integration.status.slice(1)}
                    </span>
                  </div>
                  <div className="mt-4 flex items-center justify-between">
                    <span className="text-sm text-muted-foreground">Last sync: {integration.lastSync}</span>
                    <Button variant="outline" size="sm">Configure</Button>
                  </div>
                </CardContent>
              </Card>
            ))}
          </div>
        </CardContent>
      </Card>

      {/* Available Integrations */}
      <Card>
        <CardHeader>
          <CardTitle>Available Integrations</CardTitle>
        </CardHeader>
        <CardContent>
          <div className="grid gap-4 md:grid-cols-3 lg:grid-cols-4">
            {[
              { name: 'Jira', icon: Github, category: 'Project Management' },
              { name: 'Linear', icon: Gitlab, category: 'Project Management' },
              { name: 'Notion', icon: Database, category: 'Documentation' },
              { name: 'Discord', icon: Slack, category: 'Communication' },
              { name: 'Google Calendar', icon: Globe, category: 'Calendar' },
              { name: 'AWS', icon: Database, category: 'Cloud' },
              { name: 'Vercel', icon: Globe, category: 'Deployment' },
              { name: 'Datadog', icon: AlertCircle, category: 'Monitoring' },
            ].map((integration, index) => (
              <Button key={index} variant="outline" className="h-24 flex flex-col items-center justify-center gap-3">
                <div className="h-10 w-10 rounded-lg bg-muted flex items-center justify-center">
                  <integration.icon className="h-5 w-5 text-muted-foreground" />
                </div>
                <span className="font-medium">{integration.name}</span>
                <span className="text-xs text-muted-foreground">{integration.category}</span>
              </Button>
            ))}
          </div>
        </CardContent>
      </Card>
    </div>
  );
}
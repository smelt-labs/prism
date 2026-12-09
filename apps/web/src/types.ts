export interface Website {
  website_id: string;
  name: string;
  domain: string;
  created_at: string;
}

export interface StatsSummary {
  pageviews: number;
  visitors: number;
  visits: number;
  bounces: number;
  totaltime: number;
}

export interface MetricPoint {
  x: string;
  y: number;
}

export interface ShareItem {
  share_id: string;
  website_id: string;
  name: string;
  slug: string;
  created_at: string;
}

export interface ApiKeyItem {
  api_key_id: string;
  name: string;
  key_prefix: string;
  created_at: string;
}

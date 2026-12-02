import { Notification, type NativeImage } from 'electron'

interface NotifyOptions {
  image?: NativeImage
  onClick?: () => void
}

const liveNotifications = new Set<Notification>()

export function notify(title: string, body: string, options: NotifyOptions = {}): void {
  const notification = new Notification({
    title,
    body,
    silent: true,
    ...(options.image ? { icon: options.image } : {})
  })
  liveNotifications.add(notification)
  notification.on('close', () => liveNotifications.delete(notification))
  if (options.onClick) {
    notification.on('click', options.onClick)
  }
  notification.show()
}
